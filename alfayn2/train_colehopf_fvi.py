"""Alfayn-Omega Cole-Hopf Quotient-DAG Sibling FVI + Live DAgger Trainer for SymNGP-v2.

Two-phase GPU training pipeline producing `weights/symngp_v2_colehopf.bf16`:
  - Phase A (Live On-Policy GPU DAgger + Exact VHT2 Dirichlet Calibration):
      * Maintains 4,096 parallel GPU games (`0 -> 28,672`) rolled out primarily by `SymNGP-v2`
        (75% on-policy + 25% teacher + 2.5% exploration) to eliminate covariate shift and densely
        cover off-policy recovery states.
      * Labels live boards `< 28,672` with offline GPU-resident `weights/combo_w64.i16`
        (exact 0.5-ply on open boards, exact 1.5-ply chance-averaged backup on tight `empty <= 4`
        boards), calibrated smoothly to `log_survival` continuous with `VHT2`.
      * Trains `SymNGP-v2` jointly on before-spawn states (`b_rows` + spawned children `sp1, sp2`)
        AND open afterstates (`empty >= 5, sum < 20,480`) so BOTH `play_omega` depth=0 (fast 4-leaf
        open path) and depth>=1 (exact Quotient-DAG Expectimax + VHT2 boundary) are razor-sharp.
      * Anchors `log_survival` on exact `rg32k_frontiers.vht2` / solved rung targets + terminal/win anchors.
  - Phase B (Gentle On-Policy Cole-Hopf 2-Ply Quotient-DAG Sibling FVI Polish):
      * Refines tight boards (`empty <= 4`) and late midgame (`sum >= 16,384`) with exact
        D4-deduplicated 2-ply Cole-Hopf LogSumExp chance backups grounded by `VHT2` + live DAgger anchor.

Validates `--vht2` header/integrity BEFORE touching CUDA so CPU-only negative tests exit cleanly.
"""

from __future__ import annotations

import argparse
import copy
import math
import struct
import sys
import time
from pathlib import Path
from typing import Sequence

import numpy as np
import torch
import torch.nn.functional as F

_REPO_ROOT = Path(__file__).resolve().parents[1]
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))

from alfayn2.env_gpu import Gpu2048Tables, unpack_u64_to_rows  # noqa: E402
from alfayn2.sym_ngp_v2 import (  # noqa: E402
    SymNGPv2,
    _build_all64_indices,
    count_params,
    init_lin6_from_11stage,
    init_lin6_from_2stage,
    init_lin6_from_hybrid_b14_8s,
    init_lin6_from_snk_strong,
    save_sngp,
)

VHT2_MAGIC = b"VHT2"
VHT2_HEADER_STRUCT = struct.Struct("<4sIQQiI")  # 32 bytes
L_FLOOR = -30.0

# Precomputed exact quad-companded log_survival LUT for q in 0..255
_Q_LOG_S_NP = np.empty(256, dtype=np.float32)
_Q_LOG_S_NP[0] = L_FLOOR
_Q_LOG_S_NP[255] = 0.0
for _q in range(1, 255):
    _p = 1.0 - ((255.0 - _q) / 255.0) ** 2
    _Q_LOG_S_NP[_q] = max(L_FLOOR, math.log(_p))


def validate_vht2_file(path: Path) -> tuple[int, int]:
    """Strictly validate VHT2 file header and exact byte size (CPU-only, before CUDA)."""
    if not path.is_file():
        raise FileNotFoundError(f"Missing VHT2 frontier file: {path}")
    fsize = path.stat().st_size
    if fsize < VHT2_HEADER_STRUCT.size:
        raise ValueError(f"Truncated VHT2 header ({fsize} < {VHT2_HEADER_STRUCT.size}): {path}")
    with path.open("rb") as f:
        hdr = f.read(VHT2_HEADER_STRUCT.size)
    magic, version, num_slots, num_entries, l_floor_x100, reserved = VHT2_HEADER_STRUCT.unpack(hdr)
    if magic != VHT2_MAGIC:
        raise ValueError(f"Bad VHT2 magic {magic!r} in {path}")
    if version != 1:
        raise ValueError(f"Unsupported VHT2 version {version} in {path}")
    if num_slots == 0 or (num_slots & (num_slots - 1)) != 0:
        raise ValueError(f"VHT2 num_slots={num_slots} is not a power of 2 in {path}")
    if num_entries > num_slots:
        raise ValueError(f"VHT2 num_entries={num_entries} > num_slots={num_slots} in {path}")
    if l_floor_x100 != -3000:
        raise ValueError(f"VHT2 l_floor_x100={l_floor_x100} != -3000 in {path}")
    if reserved != 0:
        raise ValueError(f"VHT2 reserved={reserved} != 0 in {path}")
    expected_size = VHT2_HEADER_STRUCT.size + 4 * num_slots
    if fsize != expected_size:
        raise ValueError(f"VHT2 file size {fsize} != expected {expected_size} in {path}")
    return num_slots, num_entries


def _d4_perms_list() -> list[list[int]]:
    perms: list[list[int]] = []
    for k in range(8):
        perm = [0] * 16
        for r in range(4):
            for c in range(4):
                r2, c2 = r, c
                if k & 4:
                    r2, c2 = c2, r2
                if k & 1:
                    c2 = 3 - c2
                if k & 2:
                    r2 = 3 - r2
                perm[4 * r2 + c2] = 4 * r + c
        perms.append(perm)
    return perms


class GpuVht2Oracle:
    """Bit-exact GPU-resident VHT2 Dirichlet frontier oracle with min-u64 D4 canonicalization."""

    def __init__(self, path: Path, device: torch.device) -> None:
        num_slots, num_entries = validate_vht2_file(path)
        self.path = path
        self.device = device
        self.num_slots = num_slots
        self.num_entries = num_entries
        self.mask = num_slots - 1

        raw = np.memmap(path, dtype="<u4", mode="r", offset=VHT2_HEADER_STRUCT.size, shape=(num_slots,))
        self._mm_raw = raw
        if len(raw) != num_slots:
            raise ValueError(f"VHT2 payload count {len(raw)} != {num_slots}")
        # Keep on CPU mmap for 8 GiB cards, or upload directly to GPU VRAM when large headroom exists (e.g. Blackwell 95 GiB)!
        nbytes = int(num_slots) * 4
        free_vram, _ = torch.cuda.mem_get_info(device) if device.type == "cuda" else (0, 0)
        if device.type == "cuda" and free_vram >= nbytes + (18 << 30):
            print(f"  [GpuVht2Oracle] Uploading {nbytes / 1e9:.2f} GiB VHT2 straight into GPU VRAM (free={free_vram / 1e9:.1f} GiB)...", flush=True)
            self.slots = torch.from_numpy(np.array(raw.view(np.int32), copy=True)).to(device)
            self.slots_on_gpu = True
        else:
            self.slots = torch.from_numpy(np.array(raw.view(np.int32), copy=True)) if nbytes <= (512 << 20) else torch.from_numpy(raw.view(np.int32))
            self.slots_on_gpu = False
        self.q_to_log_s = torch.from_numpy(_Q_LOG_S_NP.copy()).to(device)

        self.d4_perms = torch.tensor(_d4_perms_list(), dtype=torch.int64, device=device)  # (8, 16)
        self.nib_shifts = torch.arange(0, 64, 4, dtype=torch.int64, device=device)  # (16,)
        self.int64_min = int(np.uint64(0x8000_0000_0000_0000).view(np.int64))
        self.c_mul1 = int(np.uint64(0xBF58_476D_1CE4_E5B9).view(np.int64))
        self.c_mul2 = int(np.uint64(0x94D0_49BB_1331_11EB).view(np.int64))

    @torch.no_grad()
    def canon_min_u64_from_flat(self, flat: torch.Tensor) -> torch.Tensor:
        """Compute bit-exact min-u64 D4 canonical u64 (stored as int64) from (N, 16) int64 exponents."""
        syms = flat[:, self.d4_perms]  # (N, 8, 16)
        packed = torch.zeros((flat.shape[0], 8), dtype=torch.int64, device=flat.device)
        for i in range(16):
            packed = packed | ((syms[:, :, i] & 0xF) << (4 * i))
        signed_key = packed ^ self.int64_min
        return signed_key.amin(dim=1) ^ self.int64_min

    @torch.no_grad()
    def canon_min_u64_from_rows(self, rows: torch.Tensor) -> torch.Tensor:
        N = rows.shape[0]
        sh = torch.tensor([0, 4, 8, 12], dtype=torch.int32, device=rows.device)
        flat = ((rows.unsqueeze(-1) >> sh) & 0xF).reshape(N, 16).to(torch.int64)
        return self.canon_min_u64_from_flat(flat)

    @torch.no_grad()
    def mix64(self, x: torch.Tensor) -> torch.Tensor:
        x = x ^ ((x >> 30) & 0x0000_0003_FFFF_FFFF)
        x = x * self.c_mul1
        x = x ^ ((x >> 27) & 0x0000_001F_FFFF_FFFF)
        x = x * self.c_mul2
        x = x ^ ((x >> 31) & 0x0000_0001_FFFF_FFFF)
        return x

    @torch.no_grad()
    def lookup_canon(self, cb: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        N = cb.shape[0]
        if N == 0:
            empty_b = torch.zeros((0,), dtype=torch.bool, device=cb.device)
            empty_q = torch.zeros((0,), dtype=torch.int64, device=cb.device)
            empty_l = torch.zeros((0,), dtype=torch.float32, device=cb.device)
            return empty_b, empty_q, empty_l

        h = self.mix64(cb)
        tag = (h >> 44) & 0xFFFFF
        tag = torch.where(tag == 0, torch.ones_like(tag), tag)
        base = h & self.mask

        hit = torch.zeros((N,), dtype=torch.bool, device=cb.device)
        done = torch.zeros((N,), dtype=torch.bool, device=cb.device)
        q_out = torch.zeros((N,), dtype=torch.int64, device=cb.device)

        for probe in range(4):
            idx = (base + probe) & self.mask
            if self.slots_on_gpu:
                raw = self.slots[idx].to(dtype=torch.int64) & 0xFFFF_FFFF
            else:
                raw = self.slots[idx.cpu()].to(device=cb.device, dtype=torch.int64) & 0xFFFF_FFFF
            is_zero = raw == 0
            done = done | is_zero
            active = ~done
            cmask4 = raw & 0xF
            slot_tag = (raw >> 12) & 0xFFFFF
            matched = active & (cmask4 != 0) & (slot_tag == tag)
            q_out = torch.where(matched, (raw >> 4) & 0xFF, q_out)
            hit = hit | matched
            done = done | matched

        log_s = self.q_to_log_s[q_out]
        return hit, q_out, log_s

    @torch.no_grad()
    def lookup_rows(self, rows: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        cb = self.canon_min_u64_from_rows(rows)
        return self.lookup_canon(cb)


class GpuComboW64Teacher:
    """Offline GPU-resident lossless 2-stage 8x6 INT16+Outlier teacher (`weights/combo_w64.i16`).

    Used strictly offline during DAgger distillation; NEVER loaded by `play_omega`.
    """

    def __init__(self, path: Path, tables: Gpu2048Tables, device: torch.device) -> None:
        self.path = path
        self.tables = tables
        self.device = device
        t0 = time.time()

        OUT_SLOTS = 1 << 18
        out_raw = np.fromfile(path, dtype="<u8", count=OUT_SLOTS, offset=0)
        w_i16 = np.fromfile(path, dtype="<i2", offset=OUT_SLOTS * 8).reshape(2, 8, 1 << 24)
        w_f32 = w_i16.astype(np.float32)

        nz = out_raw[out_raw != 0]
        keys = (nz & 0xFFFFFFFF).astype(np.uint64) - 1
        vals_f32 = (nz >> 32).astype(np.uint32).view(np.float32)
        sts = (keys >> 27) & 0x1F
        ps = (keys >> 24) & 0x7
        idxs = keys & 0xFFFFFF
        ok = (sts < 2) & (ps < 8)
        w_f32[sts[ok], ps[ok], idxs[ok]] = vals_f32[ok]

        self.W = torch.from_numpy(w_f32.reshape(2, -1)).to(device)  # (2, 8*2^24) = 1.0 GiB VRAM
        self.idx64 = torch.tensor(_build_all64_indices(), dtype=torch.int64, device=device)
        self.sh6 = torch.tensor([0, 4, 8, 12, 16, 20], dtype=torch.int64, device=device)
        pat_ids = torch.tensor([p for _ in range(8) for p in range(8)], dtype=torch.int64, device=device)
        self.off64 = pat_ids * (1 << 24)
        self.phi_lut = torch.tensor(
            [0.0, 0.0] + [float((e - 1) * (1 << e)) for e in range(2, 16)],
            dtype=torch.float32,
            device=device,
        )

        # Calibrate smooth V_healthy[sum_bin] (15 bins of width 2048 covering 0..30,720)
        # AND collect diverse initial rollout states across all stages!
        self.v_ref_bins = torch.linspace(375_000.0, 175_000.0, 16, device=device, dtype=torch.float32)
        self.init_pool_bank = self._calibrate_and_seed_bank(n_games=64)
        print(
            f"  Loaded offline teacher {path} ({int(ok.sum()):,} outliers) in {time.time() - t0:.1f}s | "
            f"v_ref[0]={self.v_ref_bins[0]:.0f}, v_ref[8]={self.v_ref_bins[8]:.0f}, v_ref[14]={self.v_ref_bins[14]:.0f} | "
            f"seed_bank={self.init_pool_bank.shape[0]:,}",
            flush=True,
        )

    @torch.no_grad()
    def board_phi_rows(self, rows: torch.Tensor) -> torch.Tensor:
        """Exact merge-invariant score potential Phi(b) = sum_{e>=2} (e-1)*2^e for (M, 4) rows."""
        flat = self.tables.rows_to_grid(rows).reshape(rows.shape[0], 16)
        return self.phi_lut[flat].sum(dim=-1)

    @torch.no_grad()
    def f_to_logit(self, f_score: torch.Tensor) -> torch.Tensor:
        """Continuous logit mapping matching distill_sngp.rs BIT-FOR-BIT."""
        return ((f_score - 300_000.0) / 60_000.0).clamp(-14.0, 5.5)

    @torch.no_grad()
    def eval_after_rows(self, rows: torch.Tensor) -> torch.Tensor:
        """Exact 2-stage 8x6 evaluation of (M, 4) afterstate rows -> float32 (M,)."""
        M = rows.shape[0]
        if M == 0:
            return torch.zeros((0,), dtype=torch.float32, device=self.device)
        flat = self.tables.rows_to_grid(rows).reshape(M, 16)
        st = (flat.amax(dim=1) >= 14).to(torch.int64)
        v64 = flat[:, self.idx64]  # (M, 64, 6)
        k64 = (v64 << self.sh6).sum(dim=-1) + self.off64  # (M, 64)
        out = torch.empty((M,), dtype=torch.float32, device=self.device)
        m0 = st == 0
        m1 = ~m0
        if m0.any():
            out[m0] = self.W[0][k64[m0]].sum(dim=-1)
        if m1.any():
            out[m1] = self.W[1][k64[m1]].sum(dim=-1)
        return out

    @torch.no_grad()
    def _calibrate_and_seed_bank(self, n_games: int = 64) -> torch.Tensor:
        """Run fast 64-game teacher warmup to fit exact V_healthy(sum) & collect stratified states."""
        dev = self.device
        rows = self.tables.reset_boards(n_games)
        alive = torch.ones((n_games,), dtype=torch.bool, device=dev)
        bin_vals: list[list[torch.Tensor]] = [[] for _ in range(16)]
        bank_chunks: list[torch.Tensor] = []

        for ply in range(16000):
            if not alive.any():
                break
            idx = alive.nonzero(as_tuple=False).squeeze(1)
            cur = rows[idx]
            me, sm, _ = self.tables.board_stats(cur)
            done_g = (me >= 15) | (sm >= 28672)
            if done_g.any():
                alive[idx[done_g]] = False
                idx = idx[~done_g]
                if idx.numel() == 0:
                    break
                cur = rows[idx]
                sm = sm[~done_g]
            after, msc, valid = self.tables.all_4_moves(cur)
            has_mv = valid.any(dim=1)
            if (~has_mv).any():
                alive[idx[~has_mv]] = False
                idx = idx[has_mv]
                if idx.numel() == 0:
                    break
                cur = cur[has_mv]
                sm = sm[has_mv]
                after = after[has_mv]
                msc = msc[has_mv]
                valid = valid[has_mv]

            K = idx.shape[0]
            q = self.eval_after_rows(after.reshape(K * 4, 4)).reshape(K, 4) + msc.float()
            q = q.masked_fill(~valid, -1e30)
            q_best, best_d = q.max(dim=1)

            if ply % 8 == 0:
                bank_chunks.append(cur.clone())
                bins = (sm // 2048).clamp(0, 15)
                for b in range(16):
                    mb = bins == b
                    if mb.any() and len(bin_vals[b]) < 64:
                        bin_vals[b].append(q_best[mb])

            chosen = after[torch.arange(K, device=dev), best_d]
            rows[idx] = self.tables.spawn_random(chosen)

        # Fit robust 85th percentile per sum bin
        refs = []
        last_v = 375_000.0
        for b in range(16):
            if bin_vals[b]:
                cat = torch.cat(bin_vals[b], dim=0)
                v = float(torch.quantile(cat, 0.85).item())
                v = max(v, 100_000.0)
                last_v = v
            else:
                v = max(100_000.0, last_v * 0.96)
            refs.append(v)
        # Ensure gentle monotonic floor without sudden spikes
        for b in range(1, 16):
            refs[b] = min(refs[b], refs[b - 1] * 1.03)
        self.v_ref_bins = torch.tensor(refs, dtype=torch.float32, device=dev)

        if bank_chunks:
            bank = torch.cat(bank_chunks, dim=0)
            if bank.shape[0] > 65536:
                perm = torch.randperm(bank.shape[0], device=dev)[:65536]
                bank = bank[perm]
            return bank
        return self.tables.reset_boards(4096)

    @torch.no_grad()
    def v_ref_for_sum(self, b_sum: torch.Tensor) -> torch.Tensor:
        """Piecewise-linear interpolated V_healthy(sum) for (N,) tile sums."""
        pos = (b_sum.float() / 2048.0).clamp(0.0, 14.999)
        lo = pos.to(torch.int64)
        hi = (lo + 1).clamp(max=15)
        frac = pos - lo.float()
        return self.v_ref_bins[lo] * (1.0 - frac) + self.v_ref_bins[hi] * frac

    @torch.no_grad()
    def eval_q_moves(
        self,
        b_rows: torch.Tensor,
        after_rows: torch.Tensor,
        rewards: torch.Tensor,
        valid: torch.Tensor,
        b_emp: torch.Tensor,
        max_tight_1_5ply: int = 96,
    ) -> torch.Tensor:
        """Compute exact teacher Q(b, d) for (B, 4) legal moves:
        - Open boards (`emp >= 5`): exact 0.5-ply `rew + V_combo(a_d)`
        - Tight boards (`emp <= 4`, up to `max_tight_1_5ply`): exact 1.5-ply chance-averaged backup!
        """
        dev = self.device
        B = b_rows.shape[0]
        vz = valid.nonzero(as_tuple=False)
        a_leg = after_rows[vz[:, 0], vz[:, 1]]
        v_05 = self.eval_after_rows(a_leg)
        q_out = torch.full((B, 4), -1e30, dtype=torch.float32, device=dev)
        q_out[vz[:, 0], vz[:, 1]] = rewards[vz[:, 0], vz[:, 1]].float() + v_05

        # Upgrade tight boards (`emp <= 4`) to exact 1.5-ply chance-averaged `combo_w64`!
        tight_idx = (b_emp <= 4).nonzero(as_tuple=False).squeeze(1)
        if tight_idx.numel() > 0 and max_tight_1_5ply > 0:
            if tight_idx.numel() > max_tight_1_5ply:
                tight_idx = tight_idx[:max_tight_1_5ply]
            t_valid = valid[tight_idx]
            tvz = t_valid.nonzero(as_tuple=False)
            ta_rows = after_rows[tight_idx[tvz[:, 0]], tvz[:, 1]]  # (M, 4)
            M = ta_rows.shape[0]
            ta_grid = self.tables.rows_to_grid(ta_rows).reshape(M, 16)
            empty = ta_grid == 0
            ne = empty.sum(dim=1)
            nz = empty.nonzero(as_tuple=False)  # (E, 2): (parent_m, cell)
            if nz.numel() > 0:
                pm = nz[:, 0]
                ci = nz[:, 1]
                E = pm.shape[0]
                ch1 = ta_grid[pm].clone()
                ch1[torch.arange(E, device=dev), ci] = 1
                ch2 = ta_grid[pm].clone()
                ch2[torch.arange(E, device=dev), ci] = 2
                ch_flat = torch.cat([ch1, ch2], dim=0)  # (2E, 16)
                ch_parent = torch.cat([pm, pm], dim=0)
                inv_ne = 1.0 / ne[pm].float()
                ch_prob = torch.cat([0.9 * inv_ne, 0.1 * inv_ne], dim=0)

                ch_rows = self.tables.grid_to_rows(ch_flat.reshape(2 * E, 4, 4))
                ch_after, ch_rew, ch_val = self.tables.all_4_moves(ch_rows)
                ch_alive = ch_val.any(dim=1)
                ch_v = torch.full((2 * E,), -25_000.0, dtype=torch.float32, device=dev)
                if ch_alive.any():
                    cvz = ch_val.nonzero(as_tuple=False)
                    ca_leg = ch_after[cvz[:, 0], cvz[:, 1]]
                    # Evaluate in bounded chunks to keep peak VRAM small
                    ca_scores = torch.empty((ca_leg.shape[0],), dtype=torch.float32, device=dev)
                    for s0 in range(0, ca_leg.shape[0], 32768):
                        s1 = min(ca_leg.shape[0], s0 + 32768)
                        ca_scores[s0:s1] = self.eval_after_rows(ca_leg[s0:s1])
                    cq = torch.full((2 * E, 4), -1e30, dtype=torch.float32, device=dev)
                    cq[cvz[:, 0], cvz[:, 1]] = ch_rew[cvz[:, 0], cvz[:, 1]].float() + ca_scores
                    ch_v = torch.where(ch_alive, cq.amax(dim=1), ch_v)

                exp_v = torch.zeros((M,), dtype=torch.float32, device=dev)
                exp_v.scatter_add_(0, ch_parent, ch_prob * ch_v)
                t_rew = rewards[tight_idx[tvz[:, 0]], tvz[:, 1]].float()
                q_out[tight_idx[tvz[:, 0]], tvz[:, 1]] = t_rew + exp_v

        return q_out


def build_frontier_pool(
    vht: GpuVht2Oracle,
    rungs_dir: Path | None,
    f94_boards_u64: np.ndarray | None,
    max_rung_samples: int = 2_000_000,
    seed: int = 2048,
    pool_u64: np.ndarray | None = None,
) -> tuple[torch.Tensor, torch.Tensor]:
    """Assemble a diverse, exact `(cb_int64, log_s_f32)` frontier pool on GPU."""
    rng = np.random.default_rng(seed)
    all_cb: list[np.ndarray] = []
    all_q: list[np.ndarray] = []

    if rungs_dir is not None and rungs_dir.is_dir():
        bin_files = sorted(rungs_dir.glob("rung_*.bin")) + sorted(rungs_dir.glob("zip_*.bin"))
        if bin_files:
            per_file_cap = max(8_000, max_rung_samples // max(1, len(bin_files)))
            rec_dt = np.dtype([("cb", "<u8"), ("q_pml", "u1"), ("q_lo", "u1"), ("q_hi", "u1"), ("cmask4", "u1")])
            for bf in bin_files:
                sz = bf.stat().st_size
                n_rec = sz // 12
                if n_rec == 0:
                    continue
                is_top = any(bf.name.startswith(p) for p in ("rung_254", "rung_255", "rung_252", "rung_253", "rung_248"))
                cap = per_file_cap * (3 if is_top else 1)
                mm = np.memmap(bf, dtype=rec_dt, mode="r", shape=(n_rec,))
                if n_rec <= cap:
                    sel = np.arange(n_rec, dtype=np.int64)
                else:
                    sel = rng.choice(n_rec, size=cap, replace=False)
                sub = mm[sel]
                valid = sub["cmask4"] != 0
                if np.any(valid):
                    cbs = np.array(sub["cb"][valid], dtype="<u8")
                    qs = np.array(sub["q_pml"][valid], dtype=np.uint8)
                    if not bf.name.startswith("rung_255") and not bf.name.startswith("zip_255"):
                        qs = np.minimum(qs, 254)
                    all_cb.append(cbs)
                    all_q.append(qs)
                del mm

    probe_list: list[np.ndarray] = []
    for rel in (
        "out/d8_late_30720.u64",
        "out/d8_late_31744.u64",
        "out/d8_late_32256.u64",
        "out/d8_late_32512.u64",
        "out/f94_late_32256.u64",
    ):
        p = _REPO_ROOT / rel
        if p.is_file():
            arr = np.fromfile(p, dtype="<u8")
            if len(arr) > 0:
                probe_list.append(arr)

    m224_cells = np.zeros((16384, 16), dtype=np.int64)
    cores = ((0, 1, 2), (0, 1, 4), (0, 4, 8), (0, 1, 5), (1, 2, 5))
    for i in range(16384):
        if i < 8192:
            c0, c1, c2 = cores[i % len(cores)]
            rest = [j for j in range(16) if j not in (c0, c1, c2)]
            rng.shuffle(rest)
            pos = [c0, c1, c2] + rest
        else:
            pos = list(rng.permutation(16))
        m224_cells[i, pos[0]] = 14
        m224_cells[i, pos[1]] = 13
        m224_cells[i, pos[2]] = 12
        n_small = int(rng.integers(2, 13))
        m224_cells[i, pos[3 : 3 + n_small]] = rng.integers(1, 7, size=n_small)
    sh = np.arange(16, dtype=np.uint64) * 4
    m224_u64 = np.bitwise_or.reduce(m224_cells.astype(np.uint64) << sh, axis=1)
    probe_list.append(m224_u64)

    # Also synthesize DPDF/Snake RowA/RowB m248..m255 probes (32,512..32,896) so VHT2 tables
    # built on >=32,512 (e.g. rg32k_full_m248_255.vht2) populate rich frontier anchors even without rungs_dir!
    m248_cells = np.zeros((32768, 16), dtype=np.int64)
    row_forms = (
        (0, 1, 2, 3, 4, 5, 6, 7),
        (0, 1, 2, 3, 4, 5, 7, 6),
        (0, 1, 2, 3, 7, 6, 5, 4),
        (0, 1, 2, 3, 7, 6, 4, 5),
        (0, 1, 2, 6, 5, 4, 8, 9),
        (0, 1, 2, 3, 4, 8, 9, 5),
    )
    for i in range(32768):
        pat = row_forms[i % len(row_forms)]
        rest = [j for j in range(16) if j not in pat[:7]]
        rng.shuffle(rest)
        for k, val in enumerate((14, 13, 12, 11, 10, 9, 8)):
            m248_cells[i, pat[k]] = val
        # Place a second 128 or 256 or small tiles summing 0..384 across remaining cells
        m248_cells[i, rest[0]] = int(rng.choice((7, 7, 6, 8)))
        n_small = int(rng.integers(2, len(rest)))
        m248_cells[i, rest[1 : 1 + n_small]] = rng.integers(1, 6, size=n_small)
    m248_u64 = np.bitwise_or.reduce(m248_cells.astype(np.uint64) << sh, axis=1)
    probe_list.append(m248_u64)

    if pool_u64 is not None and len(pool_u64) > 0:
        probe_list.append(pool_u64)

    if f94_boards_u64 is not None and len(f94_boards_u64) > 0:
        take = min(300_000, len(f94_boards_u64))
        sel = rng.choice(len(f94_boards_u64), size=take, replace=False)
        probe_list.append(f94_boards_u64[sel])

    if probe_list:
        probes = np.unique(np.concatenate(probe_list))
        for start in range(0, len(probes), 65536):
            chunk = probes[start : start + 65536]
            b_t = torch.from_numpy(chunk.view(np.int64).copy()).to(vht.device)
            rows = unpack_u64_to_rows(b_t)
            cb = vht.canon_min_u64_from_rows(rows)
            hit, q_u8, _ = vht.lookup_canon(cb)
            if hit.any():
                all_cb.append(cb[hit].cpu().numpy().view("<u8"))
                all_q.append(q_u8[hit].cpu().numpy().astype(np.uint8))

    if not all_cb:
        raise RuntimeError(
            f"Frontier pool is empty! Neither --rungs-dir ({rungs_dir}) nor VHT2 probes yielded any hits."
        )

    cbs_all = np.concatenate(all_cb)
    qs_all = np.concatenate(all_q)
    order = np.argsort(cbs_all, kind="mergesort")
    cbs_sorted = cbs_all[order]
    qs_sorted = qs_all[order]
    keep = np.ones(len(cbs_sorted), dtype=bool)
    keep[:-1] = cbs_sorted[:-1] != cbs_sorted[1:]
    cbs_u = cbs_sorted[keep]
    qs_u = qs_sorted[keep]

    log_s_u = _Q_LOG_S_NP[qs_u]
    cb_gpu = torch.from_numpy(cbs_u.view(np.int64).copy()).to(vht.device)
    ls_gpu = torch.from_numpy(log_s_u.copy()).to(vht.device)
    return cb_gpu, ls_gpu


def build_synthetic_anchors(tables: Gpu2048Tables, n_dead: int = 16384, n_win: int = 4096, seed: int = 777) -> tuple[torch.Tensor, torch.Tensor]:
    """Build exact terminal dead (`l = -30.0`) and 32768-win (`l = 0.0`) anchor boards on GPU."""
    rng = np.random.default_rng(seed)
    dead_grids: list[np.ndarray] = []
    while len(dead_grids) < n_dead:
        batch = np.zeros((4096, 4, 4), dtype=np.int64)
        for r in range(4):
            for c in range(4):
                par = (r + c) & 1
                v = rng.integers(1, 8, size=(4096,)) * 2 - par
                batch[:, r, c] = np.clip(v, 1, 14)
        g_t = torch.from_numpy(batch).to(tables.device)
        rows = tables.grid_to_rows(g_t)
        _, _, valid = tables.all_4_moves(rows)
        is_dead = ~valid.any(dim=1)
        if is_dead.any():
            dead_grids.append(g_t[is_dead].cpu().numpy())
    dead_arr = np.concatenate(dead_grids, axis=0)[:n_dead]

    win_arr = np.zeros((n_win, 4, 4), dtype=np.int64)
    for i in range(n_win):
        pos = rng.permutation(16)
        win_arr[i].flat[pos[0]] = 15
        n_other = int(rng.integers(1, 12))
        win_arr[i].flat[pos[1 : 1 + n_other]] = rng.integers(1, 14, size=n_other)

    grids = np.concatenate([dead_arr, win_arr], axis=0)
    targets = np.concatenate(
        [np.full(n_dead, L_FLOOR, dtype=np.float32), np.zeros(n_win, dtype=np.float32)],
        axis=0,
    )
    return torch.from_numpy(grids).to(tables.device), torch.from_numpy(targets).to(tables.device)


@torch.no_grad()
def cole_hopf_lse_backup_gpu(
    after_rows: torch.Tensor,
    tables: Gpu2048Tables,
    vht: GpuVht2Oracle,
    target_model: SymNGPv2,
    depth: int = 1,
    vht_min_sum: int = 28672,
) -> torch.Tensor:
    """Compute exact D4-deduplicated Cole-Hopf LSE backup A(a) for (M, 4) afterstates,
    matching `play_omega`'s exact 1.5-ply / 2.5-ply AFTERSTATE leaf semantics!
    - Spawns all 2*emp children c; checks exact dead (-inf), win (0.0), and VHT2 Dirichlet boundary!
    - For live non-VHT2 children c:
        * depth <= 1 (1.5-ply): evaluates `max_d target_model(mv(c, d))` on AFTERSTATES!
        * depth >= 2 (2.5-ply): recurses `max_d cole_hopf_lse_backup_gpu(mv(c, d), depth-1)`.
    """
    dev = after_rows.device
    M = after_rows.shape[0]
    if M == 0:
        return torch.zeros((0,), dtype=torch.float32, device=dev)

    grid = tables.rows_to_grid(after_rows).reshape(M, 16)
    empty = grid == 0
    ne = empty.sum(dim=1)
    has_empty = ne > 0
    a_win = grid.amax(dim=1) >= 15

    need_expand = (~a_win) & has_empty
    em_mask = empty & need_expand.unsqueeze(1)
    nz = em_mask.nonzero(as_tuple=False)
    if nz.shape[0] == 0:
        out = torch.full((M,), L_FLOOR, dtype=torch.float32, device=dev)
        return torch.where(a_win, torch.zeros_like(out), out)

    parent_m = nz[:, 0]
    cell_i = nz[:, 1]
    E = parent_m.shape[0]

    ch1 = grid[parent_m].clone()
    ch1[torch.arange(E, device=dev), cell_i] = 1
    ch2 = grid[parent_m].clone()
    ch2[torch.arange(E, device=dev), cell_i] = 2
    children_flat = torch.cat([ch1, ch2], dim=0)
    ch_parent = torch.cat([parent_m, parent_m], dim=0)
    inv_ne = 1.0 / ne[parent_m].float()
    ch_prob = torch.cat([0.9 * inv_ne, 0.1 * inv_ne], dim=0)

    cb_all = vht.canon_min_u64_from_flat(children_flat)
    u_cb, inv_idx = torch.unique(cb_all, return_inverse=True)
    U = u_cb.shape[0]
    u_rows = unpack_u64_to_rows(u_cb)

    u_max, u_sum, _ = tables.board_stats(u_rows)
    u_after, _, u_valid = tables.all_4_moves(u_rows)
    u_dead = ~u_valid.any(dim=1)
    u_win = u_max >= 15

    u_vht_cand = (u_sum >= vht_min_sum) & (~u_win) & (~u_dead)
    u_vht_hit = torch.zeros((U,), dtype=torch.bool, device=dev)
    u_vht_l = torch.zeros((U,), dtype=torch.float32, device=dev)
    if u_vht_cand.any():
        cand_idx = u_vht_cand.nonzero(as_tuple=False).squeeze(1)
        hit_c, _, ls_c = vht.lookup_canon(u_cb[cand_idx])
        u_vht_hit[cand_idx] = hit_c
        u_vht_l[cand_idx] = ls_c

    u_val = torch.full((U,), float("-inf"), dtype=torch.float32, device=dev)
    u_val = torch.where(u_win, torch.zeros_like(u_val), u_val)
    u_val = torch.where(u_vht_hit, u_vht_l, u_val)

    need_nn = (~u_win) & (~u_dead) & (~u_vht_hit)
    if need_nn.any():
        nn_idx = need_nn.nonzero(as_tuple=False).squeeze(1)
        sub_after = u_after[nn_idx]
        sub_valid = u_valid[nn_idx]
        vz = sub_valid.nonzero(as_tuple=False)
        a2_rows = sub_after[vz[:, 0], vz[:, 1]]
        a2_cb = vht.canon_min_u64_from_rows(a2_rows)
        ua2_cb, a2_inv = torch.unique(a2_cb, return_inverse=True)
        ua2_rows = unpack_u64_to_rows(ua2_cb)
        if depth <= 1:
            # Exact 1.5-ply: evaluate D4-deduplicated AFTERSTATES with target_model!
            ua2_grid = tables.rows_to_grid(ua2_rows)
            ua2_win = ua2_grid.amax(dim=(1, 2)) >= 15
            ua2_vals = torch.zeros((ua2_rows.shape[0],), dtype=torch.float32, device=dev)
            need_eval = ~ua2_win
            if need_eval.any():
                ev_idx = need_eval.nonzero(as_tuple=False).squeeze(1)
                for s0 in range(0, ev_idx.shape[0], 16384):
                    s1 = min(ev_idx.shape[0], s0 + 16384)
                    with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                        lv, _ = target_model(ua2_grid[ev_idx[s0:s1]])
                    ua2_vals[ev_idx[s0:s1]] = lv.float()
        else:
            ua2_vals = cole_hopf_lse_backup_gpu(ua2_rows, tables, vht, target_model, depth=depth - 1, vht_min_sum=vht_min_sum)
        a2_vals = ua2_vals[a2_inv]
        q2 = torch.full((nn_idx.shape[0], 4), L_FLOOR, dtype=torch.float32, device=dev)
        q2[vz[:, 0], vz[:, 1]] = a2_vals
        u_val[nn_idx] = q2.amax(dim=1)

    ch_val = u_val[inv_idx]
    alive = torch.isfinite(ch_val) & (ch_val > L_FLOOR + 1e-4)
    finite_val = torch.where(alive, ch_val, torch.full_like(ch_val, -1e9))
    max_per_m = torch.full((M,), -1e9, dtype=torch.float32, device=dev)
    max_per_m.scatter_reduce_(0, ch_parent, finite_val, reduce="amax", include_self=True)
    has_alive = max_per_m > -1e8

    shift = max_per_m[ch_parent]
    w_exp = torch.where(alive, ch_prob * torch.exp((ch_val - shift).clamp(min=-80.0, max=0.0)), torch.zeros_like(ch_prob))
    sum_exp = torch.zeros((M,), dtype=torch.float32, device=dev)
    sum_exp.scatter_add_(0, ch_parent, w_exp)

    lse = torch.where(
        has_alive & (sum_exp > 0.0),
        (max_per_m + torch.log(sum_exp.clamp(min=1e-38))).clamp(min=L_FLOOR, max=0.0),
        torch.full((M,), L_FLOOR, dtype=torch.float32, device=dev),
    )
    return torch.where(a_win, torch.zeros_like(lse), lse)


def differentiable_chance_lse(
    after_rows: torch.Tensor,
    tables: Gpu2048Tables,
    vht: GpuVht2Oracle,
    model: SymNGPv2,
) -> torch.Tensor:
    """Differentiable exact 1-ply Cole-Hopf LSE A_theta(a) evaluated purely on before-spawn states s'."""
    dev = after_rows.device
    M = after_rows.shape[0]
    with torch.no_grad():
        grid = tables.rows_to_grid(after_rows).reshape(M, 16)
        empty = grid == 0
        ne = empty.sum(dim=1)
        a_win = grid.amax(dim=1) >= 15
        need_expand = (~a_win) & (ne > 0)
        nz = (empty & need_expand.unsqueeze(1)).nonzero(as_tuple=False)

    if nz.shape[0] == 0:
        out = torch.full((M,), L_FLOOR, dtype=torch.float32, device=dev)
        return torch.where(a_win, torch.zeros_like(out), out)

    with torch.no_grad():
        parent_m = nz[:, 0]
        cell_i = nz[:, 1]
        E = parent_m.shape[0]
        ch1 = grid[parent_m].clone()
        ch1[torch.arange(E, device=dev), cell_i] = 1
        ch2 = grid[parent_m].clone()
        ch2[torch.arange(E, device=dev), cell_i] = 2
        children_flat = torch.cat([ch1, ch2], dim=0)
        ch_parent = torch.cat([parent_m, parent_m], dim=0)
        inv_ne = 1.0 / ne[parent_m].float()
        ch_prob = torch.cat([0.9 * inv_ne, 0.1 * inv_ne], dim=0)

        cb_all = vht.canon_min_u64_from_flat(children_flat)
        u_cb, inv_idx = torch.unique(cb_all, return_inverse=True)
        u_rows = unpack_u64_to_rows(u_cb)
        u_grid = tables.rows_to_grid(u_rows)
        u_max, _, _ = tables.board_stats(u_rows)
        _, _, u_valid = tables.all_4_moves(u_rows)
        u_dead = ~u_valid.any(dim=1)
        u_win = u_max >= 15
        u_live = (~u_dead) & (~u_win)
        live_idx = u_live.nonzero(as_tuple=False).squeeze(1)

    u_val = torch.full((u_cb.shape[0],), L_FLOOR, dtype=torch.float32, device=dev)
    if live_idx.shape[0] > 0:
        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            lv_live, _ = model(u_grid[live_idx])
        u_val = u_val.scatter(0, live_idx, lv_live.float())
    u_val = torch.where(u_win, torch.zeros_like(u_val), u_val)

    ch_val = u_val[inv_idx]
    ch_alive = ~u_dead[inv_idx]
    with torch.no_grad():
        fin = torch.where(ch_alive, ch_val.detach(), torch.full_like(ch_val, -1e9))
        max_m = torch.full((M,), -1e9, dtype=torch.float32, device=dev)
        max_m.scatter_reduce_(0, ch_parent, fin, reduce="amax", include_self=True)
        has_alive = max_m > -1e8
        shift = max_m[ch_parent]

    w_exp = torch.where(ch_alive, ch_prob * torch.exp((ch_val - shift).clamp(min=-80.0, max=20.0)), torch.zeros_like(ch_prob))
    sum_exp = torch.zeros((M,), dtype=torch.float32, device=dev)
    sum_exp = sum_exp.scatter_add(0, ch_parent, w_exp)
    lse = torch.where(
        has_alive,
        (max_m + torch.log(sum_exp.clamp(min=1e-38))).clamp(min=L_FLOOR, max=0.0),
        torch.full((M,), L_FLOOR, dtype=torch.float32, device=dev),
    )
    return torch.where(a_win, torch.zeros_like(lse), lse)


@torch.no_grad()
def evaluate_model(
    model: SymNGPv2,
    tables: Gpu2048Tables,
    vht: GpuVht2Oracle,
    vht_cb: torch.Tensor,
    vht_ls: torch.Tensor,
    n_games: int = 256,
    vht_min_sum: int = 28672,
) -> dict[str, float]:
    """Evaluate VHT2 calibration (MAE, Pearson r), healthy-vs-jammed margin, and play_omega-matched 0->28,672 survival."""
    model.eval()
    dev = vht.device

    # 1. VHT2 calibration on 4,096 stratified frontier boards
    n_eval = min(4096, vht_cb.shape[0])
    step = max(1, vht_cb.shape[0] // n_eval)
    sub_cb = vht_cb[::step][:n_eval]
    sub_y = vht_ls[::step][:n_eval]
    sub_g = tables.rows_to_grid(unpack_u64_to_rows(sub_cb))
    with torch.amp.autocast("cuda", dtype=torch.bfloat16):
        pred_l, _ = model(sub_g)
    pred_l = pred_l.float()
    mae = float((pred_l - sub_y).abs().mean().item())
    y_c = sub_y - sub_y.mean()
    p_c = pred_l - pred_l.mean()
    denom = float(torch.sqrt((y_c * y_c).sum() * (p_c * p_c).sum()).item())
    corr = float((y_c * p_c).sum().item() / max(denom, 1e-12))

    # 2. Healthy vs jammed discrimination check (exact E2E probe boards!)
    healthy_4 = torch.tensor([[14, 13, 11, 10], [6, 7, 8, 9], [5, 4, 3, 3], [0, 0, 0, 0]], dtype=torch.int64, device=dev)
    jammed_4 = torch.tensor([[3, 14, 4, 13], [11, 5, 10, 6], [7, 9, 8, 3], [0, 0, 0, 0]], dtype=torch.int64, device=dev)
    healthy_3 = torch.tensor([[14, 13, 11, 10], [6, 7, 8, 9], [5, 4, 3, 2], [0, 0, 0, 2]], dtype=torch.int64, device=dev)
    jammed_3 = torch.tensor([[2, 14, 3, 13], [11, 4, 10, 5], [6, 9, 7, 8], [0, 0, 2, 0]], dtype=torch.int64, device=dev)
    probes = torch.stack([healthy_4, jammed_4, healthy_3, jammed_3], dim=0)
    with torch.amp.autocast("cuda", dtype=torch.bfloat16):
        pl, _ = model(probes)
    pl = pl.float().tolist()
    margin4 = pl[0] - pl[1]
    margin3 = pl[2] - pl[3]

    if n_games <= 0:
        return {
            "vht_mae": mae,
            "vht_r": corr,
            "margin4": margin4,
            "margin3": margin3,
            "h4_l": pl[0],
            "p8192": 0.0,
            "p16384": 0.0,
            "p28672": 0.0,
            "vht_hit": 0.0,
            "p_vht": 0.0,
            "mean_msum": 0.0,
        }

    # 3. Fast GPU rollout (0 -> 28,672) matching play_omega's exact 0.5/1.5-ply AFTERSTATE policy:
    #    - depth=0 (0.5-ply afterstate) on open boards (emp >= 5 && sum < 20,480)
    #    - depth=1 (1.5-ply Cole-Hopf LSE on afterstates + VHT2) on tight or late boards (emp <= 4 || sum >= 20,480)
    rows = tables.reset_boards(n_games)
    alive = torch.ones((n_games,), dtype=torch.bool, device=dev)
    reached_28k = torch.zeros((n_games,), dtype=torch.bool, device=dev)
    hit_vht_28k = torch.zeros((n_games,), dtype=torch.bool, device=dev)
    reached_16k = torch.zeros((n_games,), dtype=torch.bool, device=dev)
    reached_8k = torch.zeros((n_games,), dtype=torch.bool, device=dev)
    max_sums = torch.zeros((n_games,), dtype=torch.int64, device=dev)
    for _ in range(16000):
        if not alive.any():
            break
        act = alive.nonzero(as_tuple=False).squeeze(1)
        r_act = rows[act]
        max_e, tsum, emp = tables.board_stats(r_act)
        max_sums[act] = torch.maximum(max_sums[act], tsum)
        reached_8k[act] = reached_8k[act] | (max_e >= 13)
        reached_16k[act] = reached_16k[act] | (max_e >= 14)
        hit_28 = (tsum >= vht_min_sum) | (max_e >= 15)
        if hit_28.any():
            h28_act = act[hit_28]
            reached_28k[h28_act] = True
            vh, _, _ = vht.lookup_rows(r_act[hit_28])
            hit_vht_28k[h28_act] = hit_vht_28k[h28_act] | vh | (max_e[hit_28] >= 15)
            # Stop once VHT2 hits, or after passing vht_min_sum + 768
            stop_28 = vh | (max_e[hit_28] >= 15) | (tsum[hit_28] >= (vht_min_sum + 768))
            alive[h28_act[stop_28]] = False
            keep = torch.ones_like(hit_28)
            keep[hit_28] = ~stop_28
        else:
            keep = torch.ones_like(hit_28)
        if not keep.any():
            break
        act = act[keep]
        r_act = r_act[keep]
        tsum = tsum[keep]
        emp = emp[keep]

        after, _, valid = tables.all_4_moves(r_act)
        has_move = valid.any(dim=1)
        alive[act[~has_move]] = False
        if not has_move.any():
            break
        act = act[has_move]
        after = after[has_move]
        valid = valid[has_move]
        tsum = tsum[has_move]
        emp = emp[has_move]

        K = act.shape[0]
        q_scores = torch.full((K, 4), -1e9, dtype=torch.float32, device=dev)
        is_open = (emp >= 4) & (tsum < 30720)
        if is_open.any():
            o_idx = is_open.nonzero(as_tuple=False).squeeze(1)
            ov = valid[o_idx].nonzero(as_tuple=False)
            oa = after[o_idx[ov[:, 0]], ov[:, 1]]
            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                ol, _ = model(tables.rows_to_grid(oa))
            q_scores[o_idx[ov[:, 0]], ov[:, 1]] = ol.float()
        if (~is_open).any():
            t_idx = (~is_open).nonzero(as_tuple=False).squeeze(1)
            tv = valid[t_idx].nonzero(as_tuple=False)
            ta = after[t_idx[tv[:, 0]], tv[:, 1]]
            tl = cole_hopf_lse_backup_gpu(ta, tables, vht, model, depth=1, vht_min_sum=vht_min_sum)
            q_scores[t_idx[tv[:, 0]], tv[:, 1]] = tl

        best_d = q_scores.argmax(dim=1)
        next_after = after[torch.arange(K, device=dev), best_d]
        rows[act] = tables.spawn_random(next_after)

    n28 = int(reached_28k.sum().item())
    nvht = int(hit_vht_28k.sum().item())
    return {
        "vht_mae": mae,
        "vht_r": corr,
        "margin4": margin4,
        "margin3": margin3,
        "h4_l": pl[0],
        "p8192": float(reached_8k.float().mean().item()),
        "p16384": float(reached_16k.float().mean().item()),
        "p28672": float(reached_28k.float().mean().item()),
        "vht_hit": float(nvht / max(1, n28)),
        "p_vht": float(nvht / max(1, n_games)),
        "mean_msum": float(max_sums.float().mean().item()),
    }


def _update_ema(ema_model: SymNGPv2, model: SymNGPv2, tau: float) -> None:
    with torch.no_grad():
        for p_e, p_m in zip(ema_model.parameters(), model.parameters()):
            p_e.data.mul_(tau).add_(p_m.data, alpha=1.0 - tau)


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        description="Alfayn-Omega Cole-Hopf Quotient-DAG Sibling FVI + Live DAgger Trainer for SymNGP-v2."
    )
    p.add_argument(
        "--vht2", "--frontiers", "--frontier", "--boundary",
        dest="vht2",
        type=str,
        default="weights/rg32k_frontiers.vht2",
        help="Path to exact rg32k_frontiers.vht2 Dirichlet boundary table",
    )
    p.add_argument(
        "--rungs-dir",
        type=str,
        default="/mnt/steamlibrary/alfayn_rg/rungs",
        help="Optional solved rungs directory for dense frontier anchor sampling",
    )
    p.add_argument(
        "--teacher-w64",
        type=str,
        default="weights/combo_w64.i16",
        help="Offline 2-stage 8x6 INT16+Outlier DAgger teacher path (empty to disable)",
    )
    p.add_argument(
        "--f94-data",
        type=str,
        default="out/f94_boards.bin",
        help="Path to f94_boards.bin expert dataset for auxiliary anchoring",
    )
    p.add_argument(
        "--out", "--output", "--save", "--weights-out", "-o",
        dest="out",
        type=str,
        default="weights/symngp_v2_colehopf.bf16",
        help="Output SNGP BF16 weight path",
    )
    p.add_argument(
        "--ckpt-dir",
        type=str,
        default="/mnt/steamlibrary/alfayn_rg/checkpoints",
        help="Checkpoint directory on disk2",
    )
    p.add_argument("--lin-bits", type=int, default=23, help="6-tuple linear hash bits (default 23 = 158 MB BF16)")
    p.add_argument(
        "--steps", "--iters", "--max-steps",
        dest="steps",
        type=int,
        default=18000,
        help="Total training steps (Phase A Live DAgger + Phase B Cole-Hopf FVI polish)",
    )
    p.add_argument(
        "--warmstart-steps",
        type=int,
        default=15000,
        help="Number of Phase A Live DAgger + frontier calibration steps before Phase B FVI polish",
    )
    p.add_argument("--batch-boards", type=int, default=1024, help="Live DAgger batch size")
    p.add_argument("--vht-batch", type=int, default=1024, help="Frontier VHT2 anchor batch size")
    p.add_argument("--fvi-batch", type=int, default=192, help="Phase B live Cole-Hopf FVI batch size")
    p.add_argument("--pool-size", type=int, default=4096, help="Parallel GPU rollout pool size")
    p.add_argument("--lr", type=float, default=6.0e-4, help="Base AdamW MLP learning rate (tables use 5x)")
    p.add_argument("--eval-every", type=int, default=2000, help="Evaluation & checkpoint interval")
    p.add_argument("--eval-games", type=int, default=256, help="Games per periodic 0->28,672 evaluation")
    p.add_argument("--seed", type=int, default=2048, help="Deterministic RNG seed")
    p.add_argument("--freeze-mlp", action="store_true", help="Freeze MLP/emb/Kronecker and train ONLY lin6")
    p.add_argument("--resume", type=str, default=None, help="Optional .pt checkpoint to resume from")
    p.add_argument("--init-sngp", type=str, default=None, help="Optional pre-packed .bf16 SNGP file to initialize weights from")
    p.add_argument(
        "--init-hybrid-late",
        type=str,
        default=None,
        help="Optional 9-stage or 11-stage HASHBITS=20 late table for lin_bits=26 Hybrid Base-14 + 8-late init",
    )
    p.add_argument("--c0-s0", type=float, default=260_000.0, help="Affine center C0 for Hybrid Stage-0 Base-14")
    p.add_argument("--scale-s0", type=float, default=60_000.0, help="Affine scale for Hybrid Stage-0 Base-14")
    p.add_argument(
        "--init-11stage",
        type=str,
        default=None,
        help="Optional 11-stage HASHBITS=20 8x6 float32 table for lin_bits=25 init",
    )
    p.add_argument(
        "--init-2stage",
        type=str,
        default=None,
        help="Optional 2-stage 8x6 float32 table (STAGE_EXP=13) for exact zero-collision lin_bits=24 init",
    )
    p.add_argument(
        "--freeze-lin6",
        action="store_true",
        help="Freeze lin6 in exact BF16 and train only residual emb6+Kronecker+4-layer SwiGLU MLP",
    )
    p.add_argument("--c0", type=float, default=50_000.0, help="Affine center C0 for lin6 initialization")
    p.add_argument("--scale", type=float, default=17_000.0, help="Affine scale for lin6 initialization")
    p.add_argument("--no-bake-phi", action="store_true", help="Do not add Phi(b) when packing pure P(32768) 2-stage table")
    p.add_argument(
        "--mlp-reg-pre28",
        type=float,
        default=2.0,
        help="L2 penalty on mlp_logit for <28,672 boards when --freeze-lin6 is set (prevents hash noise)",
    )
    p.add_argument(
        "--init-snk",
        type=str,
        default="weights/snk_strong_w64.bin",
        help="Optional 1-stage 8x6 snk_strong_w64.bin for zero-collision Base-15 lin6 init",
    )
    p.add_argument(
        "--init-lin",
        type=str,
        default=None,
        help="Optional Hogwild Kaczmarz distilled lin6+lin_r24 float32 file (from distill_sngp)",
    )
    p.add_argument(
        "--lin-lr-scale",
        type=float,
        default=0.04,
        help="LR multiplier for pre-initialized lin6 table (keep small to preserve 0..16k perfection)",
    )
    p.add_argument(
        "--vht2-min-sum",
        type=int,
        default=28672,
        help="Minimum tile sum for VHT2 Dirichlet boundary lookups (e.g., 32512 for full m248..255)",
    )
    p.add_argument(
        "--rollout-max-sum",
        type=int,
        default=0,
        help="Rollout reset ceiling (0 = same as --vht2-min-sum)",
    )
    p.add_argument("--pool-u64", type=str, default="", help="Optional .u64 board bank for live 16K..32K rollout resets (used alongside or without teacher)")
    p.add_argument("--log-every", type=int, default=500, help="Logging interval in training steps")
    p.add_argument("--skip-eval0", action="store_true", help="Skip step-0 evaluation rollout before training starts")
    return p


def main(argv: Sequence[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)

    # 1. STRICT VHT2 validation BEFORE touching CUDA (CPU-safe negative E2E contract!)
    vht_path = Path(args.vht2)
    try:
        num_slots, num_entries = validate_vht2_file(vht_path)
    except Exception as exc:
        print(f"ERROR: invalid VHT2 frontier table ({vht_path}): {exc}", file=sys.stderr)
        return 1

    if args.steps <= 0:
        print(f"ERROR: --steps must be >= 1, got {args.steps}", file=sys.stderr)
        return 1

    if not torch.cuda.is_available():
        print("ERROR: CUDA GPU required for Cole-Hopf FVI training (no CUDA device visible)", file=sys.stderr)
        return 1

    torch.manual_seed(args.seed)
    np.random.seed(args.seed)
    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    t0 = time.time()
    print(
        f"train_colehopf_fvi: VHT2={vht_path} ({num_entries:,}/{num_slots:,} slots), "
        f"lin_bits={args.lin_bits}, steps={args.steps} (phaseA={args.warmstart_steps}), out={args.out}",
        flush=True,
    )

    tables = Gpu2048Tables(dev)
    vht = GpuVht2Oracle(vht_path, dev)

    # Load offline GPU DAgger teacher (weights/combo_w64.i16) if present
    teacher: GpuComboW64Teacher | None = None
    if args.teacher_w64:
        tp = Path(args.teacher_w64)
        if tp.is_file():
            teacher = GpuComboW64Teacher(tp, tables, dev)
        else:
            print(f"  WARNING: offline teacher not found at {tp}; falling back to f94_boards.bin", flush=True)

    # Load f94 expert dataset if available
    f94_path = Path(args.f94_data)
    f94_boards_gpu = None
    f94_vals_gpu = None
    f94_boards_u64 = None
    f94_late_idx = None
    if f94_path.is_file():
        dt = np.dtype([("board", "<u8"), ("v", "<f4", (4,))])
        arr = np.fromfile(f94_path, dtype=dt)
        f94_boards_u64 = arr["board"]
        f94_boards_gpu = torch.from_numpy(arr["board"].view(np.int64).copy()).to(dev)
        f94_vals_gpu = torch.from_numpy(arr["v"].astype(np.float32).copy()).to(dev) * 0.01
        s16_chunks: list[torch.Tensor] = []
        s8_chunks: list[torch.Tensor] = []
        for c0 in range(0, len(arr), 1_000_000):
            c1 = min(len(arr), c0 + 1_000_000)
            c_rows = unpack_u64_to_rows(f94_boards_gpu[c0:c1])
            c_me, c_sum, _ = tables.board_stats(c_rows)
            m16 = (c_me == 14) & (c_sum >= 16384) & (c_sum < 28672)
            if m16.any():
                s16_chunks.append(m16.nonzero(as_tuple=False).squeeze(1) + c0)
            m8 = (c_me == 13) & (c_sum >= 8192) & (c_sum < 16384)
            if m8.any():
                s8_chunks.append(m8.nonzero(as_tuple=False).squeeze(1) + c0)
        f94_16k_idx = torch.cat(s16_chunks, dim=0) if s16_chunks else None
        f94_8k_idx = torch.cat(s8_chunks, dim=0) if s8_chunks else None
        print(
            f"  Loaded {len(arr):,} f94 boards (8k..16k={0 if f94_8k_idx is None else f94_8k_idx.shape[0]:,}, "
            f"16k..28.6k={0 if f94_16k_idx is None else f94_16k_idx.shape[0]:,}) in {time.time() - t0:.1f}s",
            flush=True,
        )
    else:
        f94_16k_idx = None
        f94_8k_idx = None

    pool_u64_np: np.ndarray | None = None
    pool_u64_rows: torch.Tensor | None = None
    if args.pool_u64:
        pp = Path(args.pool_u64)
        if pp.is_file():
            pool_u64_np = np.fromfile(pp, dtype="<u8")
            if len(pool_u64_np) > 0:
                pool_u64_gpu = torch.from_numpy(pool_u64_np.view(np.int64).copy()).to(dev)
                pool_u64_rows = unpack_u64_to_rows(pool_u64_gpu)
                print(f"  Loaded {len(pool_u64_np):,} pool boards from {pp}", flush=True)

    rungs_dir = Path(args.rungs_dir) if args.rungs_dir else None
    vht_cb, vht_ls = build_frontier_pool(
        vht, rungs_dir, f94_boards_u64, seed=args.seed, pool_u64=pool_u64_np
    )
    rollout_max_sum = args.rollout_max_sum if args.rollout_max_sum > 0 else args.vht2_min_sum
    print(
        f"  Built exact frontier pool: {vht_cb.shape[0]:,} unique states "
        f"(mean log_s={float(vht_ls.mean().item()):.3f}, min={float(vht_ls.min().item()):.2f}, "
        f"max={float(vht_ls.max().item()):.3f})",
        flush=True,
    )

    anc_grids, anc_ls = build_synthetic_anchors(tables, seed=args.seed + 17)

    if args.lin_bits == 26:
        # Hybrid Base-14 (114.89 MiB) + 8-stage H20 (128 MiB) + default emb_bits=16/kr_dim=16 MLP = 252.2 MiB <= 256 MiB!
        model = SymNGPv2(
            lin_bits=26,
            emb_dim=4,
            mlp_dim=128,
            mlp_layers=4,
        ).to(dev)
    elif args.lin_bits in (24, 27):
        model = SymNGPv2(
            lin_bits=args.lin_bits,
            emb_dim=4,
            mlp_dim=192,
            mlp_layers=4,
            emb_bits=15,
            r24_bits=16,
            kr_dim=8,
        ).to(dev)
    else:
        model = SymNGPv2(lin_bits=args.lin_bits).to(dev)
    has_init_lin = False
    if args.resume and Path(args.resume).is_file():
        ck = torch.load(args.resume, map_location=dev, weights_only=False)
        model.load_state_dict(ck["model"])
        has_init_lin = True
        print(f"  Resumed weights from {args.resume}", flush=True)
    elif args.init_sngp and Path(args.init_sngp).is_file():
        model.load_sngp(args.init_sngp)
        has_init_lin = True
        print(f"  Initialized weights from SNGP BF16 {args.init_sngp} | head_b0={float(model.out_head.bias.data[0].item()):+.4f}", flush=True)
    elif args.init_hybrid_late and Path(args.init_hybrid_late).is_file() and model.use_hybrid_b14_8s:
        t_init = time.time()
        init_lin6_from_hybrid_b14_8s(
            model,
            args.teacher_w64 or "weights/combo_w64.i16",
            args.init_hybrid_late,
            c0_s0=args.c0_s0,
            scale_s0=args.scale_s0,
            c0_late=args.c0,
            scale_late=args.scale,
        )
        has_init_lin = True
        print(
            f"  Initialized Hybrid lin_bits=26 (Base-14 Stage 0 + 8-stage H20 Late = 242.9 MiB BF16) "
            f"in {time.time() - t_init:.1f}s | std6={float(model.lin6.weight.std().item()):.4f}",
            flush=True,
        )
    elif args.init_11stage and Path(args.init_11stage).is_file() and model.use_11stage_h20:
        t_init = time.time()
        init_lin6_from_11stage(model, args.init_11stage, c0=args.c0, scale=args.scale)
        has_init_lin = True
        print(
            f"  Initialized 11-stage HASHBITS=20 lin6 (11*8*2^20 = 92.27M = 176.0 MiB BF16) from {args.init_11stage} "
            f"in {time.time() - t_init:.1f}s | c0={args.c0:.0f}, scale={args.scale:.0f}, std6={float(model.lin6.weight.std().item()):.4f}",
            flush=True,
        )
    elif args.init_2stage and Path(args.init_2stage).is_file() and model.use_exact_2stage:
        t_init = time.time()
        init_lin6_from_2stage(model, args.init_2stage, c0=args.c0, scale=args.scale, bake_phi=(not args.no_bake_phi))
        has_init_lin = True
        print(
            f"  Initialized exact 2-stage lin6 (8*13^6 + 8*15^6 = 129.74M, ZERO collisions!) from {args.init_2stage} "
            f"in {time.time() - t_init:.1f}s | c0={args.c0:.0f}, scale={args.scale:.0f}, std6={float(model.lin6.weight.std().item()):.4f}",
            flush=True,
        )
    elif args.init_snk and Path(args.init_snk).is_file() and model.use_exact_base15:
        t_init = time.time()
        bias0 = init_lin6_from_snk_strong(model, args.init_snk, c0=args.c0, scale=args.scale)
        has_init_lin = True
        print(
            f"  Initialized exact Base-15 lin6 (8 x 15^6 = 91.125M, ZERO collisions!) from {args.init_snk} "
            f"in {time.time() - t_init:.1f}s | bias0={bias0:+.4f}, std6={float(model.lin6.weight.std().item()):.4f}",
            flush=True,
        )
    elif args.init_lin and Path(args.init_lin).is_file():
        lin_raw = np.fromfile(args.init_lin, dtype="<f4")
        n6 = 8 * model.lin_size
        n24 = 1 << model.r24_bits
        if len(lin_raw) != n6 + n24:
            raise ValueError(f"--init-lin length {len(lin_raw)} != expected {n6 + n24}")
        with torch.no_grad():
            model.lin6.weight.copy_(torch.from_numpy(lin_raw[:n6].copy()).view(n6, 1).to(dev))
            model.lin_r24.weight.copy_(torch.from_numpy(lin_raw[n6:].copy()).view(n24, 1).to(dev))
            model.out_head.weight[0].zero_()
            model.out_head.bias[0] = 0.0
        has_init_lin = True
        print(
            f"  Initialized lin6 ({n6:,}) + lin_r24 ({n24:,}) from {args.init_lin}",
            flush=True,
        )

    # Keep hashed 8-tuple lin_r24 frozen at 0.0 so zero 8-tuple hash collision noise pollutes exact lin6!
    model.lin_r24.weight.requires_grad_(False)
    if args.freeze_lin6:
        with torch.no_grad():
            model.lin6.weight.copy_(model.lin6.weight.to(torch.bfloat16).to(model.lin6.weight.dtype))
        model.lin6.weight.requires_grad_(False)
        print("  Froze lin6 in exact BF16 (training ONLY nonlinear residual backbone!)", flush=True)
    if args.freeze_mlp:
        for name, param in model.named_parameters():
            if name != "lin6.weight":
                param.requires_grad_(False)
        print("  Froze MLP/emb/Kronecker (training ONLY lin6 for 100% sngp_cprob_search parity!)", flush=True)
    init_head_b0 = float(model.out_head.bias.data[0].item())

    ema_model = copy.deepcopy(model).to(dev).eval()
    for p in ema_model.parameters():
        p.requires_grad_(False)

    n_params = count_params(model)
    print(f"  SymNGPv2(lin_bits={args.lin_bits}, 2stage={model.use_exact_2stage}): {n_params:,} params ({n_params * 2 / 1048576:.2f} MiB BF16)", flush=True)

    lin_params = [p for p in model.lin6.parameters() if p.requires_grad]
    emb_params = [
        p for p in (
            list(model.emb6.parameters())
            + list(model.kr_r24_a.parameters())
            + list(model.kr_r24_b.parameters())
            + list(model.kr_c23_a.parameters())
            + list(model.kr_c23_b.parameters())
            + list(model.stage_emb.parameters())
        )
        if p.requires_grad
    ]
    spec_ids = {id(p) for p in model.lin6.parameters()} | {id(p) for p in model.lin_r24.parameters()} | {id(p) for p in emb_params}
    mlp_params = [p for p in model.parameters() if id(p) not in spec_ids and p.requires_grad]
    lin_lr_mult = args.lin_lr_scale if has_init_lin else 5.0
    param_groups = []
    if lin_params:
        param_groups.append({"params": lin_params, "lr": args.lr * lin_lr_mult, "weight_decay": 0.0})
    if emb_params:
        param_groups.append({"params": emb_params, "lr": args.lr * 2.5, "weight_decay": 1e-4})
    if mlp_params:
        param_groups.append({"params": mlp_params, "lr": args.lr, "weight_decay": 1e-5})
    opt = torch.optim.AdamW(param_groups)

    ckpt_dir = Path(args.ckpt_dir)
    ckpt_dir.mkdir(parents=True, exist_ok=True)
    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)

    # Initialize live DAgger / FVI rollout pool stratified across 0..rollout_max_sum!
    if pool_u64_rows is not None and pool_u64_rows.shape[0] > 0:
        sel0 = torch.randint(0, pool_u64_rows.shape[0], (args.pool_size,), device=dev)
        pool_rows = pool_u64_rows[sel0].clone()
        n_fresh = args.pool_size // 4
        pool_rows[:n_fresh] = tables.reset_boards(n_fresh)
    elif teacher is not None and teacher.init_pool_bank.shape[0] >= args.pool_size:
        sel0 = torch.randint(0, teacher.init_pool_bank.shape[0], (args.pool_size,), device=dev)
        pool_rows = teacher.init_pool_bank[sel0].clone()
        n_fresh = args.pool_size // 4
        pool_rows[:n_fresh] = tables.reset_boards(n_fresh)
    else:
        pool_rows = tables.reset_boards(args.pool_size)

    n_student_pool = (args.pool_size * 3) // 4

    warm_steps = min(args.warmstart_steps, args.steps)
    best_score = -1e9
    if has_init_lin and not args.skip_eval0:
        ev0 = evaluate_model(
            model, tables, vht, vht_cb, vht_ls,
            n_games=min(args.eval_games, 128),
            vht_min_sum=args.vht2_min_sum,
        )
        print(
            f"  >>> [EVAL step     0] VHT2 MAE={ev0['vht_mae']:.4f} r={ev0['vht_r']:.4f} | "
            f"h4={ev0['h4_l']:.3f} m4={ev0['margin4']:+.3f} m3={ev0['margin3']:+.3f} | "
            f"msum={ev0['mean_msum']:.0f} P(8k)={100*ev0['p8192']:.1f}% P(16k)={100*ev0['p16384']:.1f}% "
            f"P(28.6k)={100*ev0['p28672']:.1f}% VHT_hit={100*ev0['vht_hit']:.1f}% (P_vht={100*ev0['p_vht']:.1f}%)",
            flush=True,
        )

    t_tr = time.time()
    loss_acc = vht_acc = fvi_acc = top1_acc = top1_f94_acc = 0.0
    n_log = n_top1 = n_top1_f94 = 0

    for step in range(1, args.steps + 1):
        in_phase_b = step > warm_steps
        if not in_phase_b:
            prog = step / max(1, warm_steps)
            mult = 0.08 + 0.92 * 0.5 * (1.0 + math.cos(math.pi * prog))
            if lin_params:
                opt.param_groups[0]["lr"] = args.lr * lin_lr_mult * mult
                if len(opt.param_groups) > 1:
                    opt.param_groups[1]["lr"] = args.lr * 2.5 * mult
                if len(opt.param_groups) > 2:
                    opt.param_groups[2]["lr"] = args.lr * mult
            else:
                opt.param_groups[0]["lr"] = args.lr * 2.5 * mult
                if len(opt.param_groups) > 1:
                    opt.param_groups[1]["lr"] = args.lr * mult
        else:
            b_steps = max(1, args.steps - warm_steps)
            prog = (step - warm_steps) / b_steps
            mult = 0.05 + 0.95 * 0.5 * (1.0 + math.cos(math.pi * prog))
            if lin_params:
                opt.param_groups[0]["lr"] = args.lr * lin_lr_mult * 0.35 * mult
                if len(opt.param_groups) > 1:
                    opt.param_groups[1]["lr"] = args.lr * 0.8 * mult
                if len(opt.param_groups) > 2:
                    opt.param_groups[2]["lr"] = args.lr * 0.25 * mult
            else:
                opt.param_groups[0]["lr"] = args.lr * 0.8 * mult
                opt.param_groups[1]["lr"] = args.lr * 0.25 * mult

        model.train()
        opt.zero_grad(set_to_none=True)
        total_loss = torch.zeros((), device=dev, dtype=torch.float32)

        # ---- (1) Exact VHT2 Frontier Dirichlet Anchor Loss (ALWAYS active!) ----
        vi = torch.randint(0, vht_cb.shape[0], (args.vht_batch,), device=dev)
        vg = tables.rows_to_grid(unpack_u64_to_rows(vht_cb[vi]))
        vy = vht_ls[vi]

        ai = torch.randint(0, anc_grids.shape[0], (128,), device=dev)
        all_vg = torch.cat([vg, anc_grids[ai]], dim=0)
        all_vy = torch.cat([vy, anc_ls[ai]], dim=0)

        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            vl_pred, _ = model(all_vg)
        loss_vht = F.smooth_l1_loss(vl_pred.float(), all_vy, beta=0.15)
        total_loss = total_loss + 5.0 * loss_vht

        # ---- (2) Live On-Policy Pure-AFTERSTATE Pool Rollout + Optional DAgger (`combo_w64.i16`) ----
        with torch.no_grad():
            p_max, p_sum, p_emp = tables.board_stats(pool_rows)
            after_p, rew_p, valid_p = tables.all_4_moves(pool_rows)
            dead_p = (~valid_p.any(dim=1)) | (p_max >= 15) | (p_sum >= rollout_max_sum)
            if dead_p.any():
                d_idx = dead_p.nonzero(as_tuple=False).squeeze(1)
                n_res = d_idx.shape[0]
                fresh = tables.reset_boards(n_res)
                if n_res >= 4:
                    n_inj = (n_res * 3) // 4 if pool_u64_rows is not None else ((n_res * 35) // 100)
                    if pool_u64_rows is not None and pool_u64_rows.shape[0] > 0:
                        inj_sel = torch.randint(0, pool_u64_rows.shape[0], (n_inj,), device=dev)
                        fresh[:n_inj] = pool_u64_rows[inj_sel]
                    elif f94_16k_idx is not None and (step & 1) == 0:
                        inj_sel = f94_16k_idx[torch.randint(0, f94_16k_idx.shape[0], (n_inj,), device=dev)]
                        fresh[:n_inj] = unpack_u64_to_rows(f94_boards_gpu[inj_sel])
                    elif teacher is not None and teacher.init_pool_bank.shape[0] > 0:
                        inj_sel = torch.randint(0, teacher.init_pool_bank.shape[0], (n_inj,), device=dev)
                        fresh[:n_inj] = teacher.init_pool_bank[inj_sel]
                pool_rows[d_idx] = fresh
                after_p, rew_p, valid_p = tables.all_4_moves(pool_rows)

            stu_end = args.pool_size if teacher is None else (n_student_pool if step > 300 else (args.pool_size // 2))
            qp_all = torch.full((args.pool_size, 4), -1e30, dtype=torch.float32, device=dev)

            v_stu = valid_p[:stu_end]
            svz_p = v_stu.nonzero(as_tuple=False)
            sa_p = after_p[svz_p[:, 0], svz_p[:, 1]]
            model.eval()
            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                sl_p, _ = model(tables.rows_to_grid(sa_p))
            model.train()
            qp_all[svz_p[:, 0], svz_p[:, 1]] = sl_p.float()

            if teacher is not None and stu_end < args.pool_size:
                v_tch = valid_p[stu_end:]
                tvz_p = v_tch.nonzero(as_tuple=False)
                ta_p = after_p[stu_end + tvz_p[:, 0], tvz_p[:, 1]]
                tl_p = teacher.eval_after_rows(ta_p) + rew_p[stu_end + tvz_p[:, 0], tvz_p[:, 1]].float()
                qp_all[stu_end + tvz_p[:, 0], tvz_p[:, 1]] = tl_p

            exp_mask = torch.rand((args.pool_size,), device=dev) < 0.015
            if exp_mask.any():
                noise = torch.rand((args.pool_size, 4), device=dev) * 1e6
                qp_all = torch.where(exp_mask.unsqueeze(1) & valid_p, noise, qp_all)
            bd_p = qp_all.argmax(dim=1)
            nxt_p = after_p[torch.arange(args.pool_size, device=dev), bd_p]
            pool_rows = tables.spawn_random(nxt_p)

        if teacher is not None:
            with torch.no_grad():
                # Sample DAgger batch heavily favoring Stage-1 (16k..rollout_max_sum) & tight boards (emp <= 4)
                b_dag = args.batch_boards if not in_phase_b else max(384, args.batch_boards // 2)
                _, p_sum2, p_emp2 = tables.board_stats(pool_rows)
                samp_w = torch.ones((args.pool_size,), dtype=torch.float32, device=dev)
                samp_w = samp_w + torch.where(p_emp2 <= 4, 2.5, 0.0) + torch.where(p_sum2 >= 16384, 4.0, 0.0) + torch.where(p_sum2 >= 28672, 8.0, 0.0)
                sel_d = torch.multinomial(samp_w, b_dag, replacement=False)
                b_rows = pool_rows[sel_d]

                after_rows, rewards, valid = tables.all_4_moves(b_rows)
                has_any = valid.any(dim=1)
                b_rows = b_rows[has_any]
                after_rows = after_rows[has_any]
                rewards = rewards[has_any]
                valid = valid[has_any]
                B_cur = b_rows.shape[0]
                _, b_sum, b_emp = tables.board_stats(b_rows)

                # Exact teacher Q(b, d): 0.5-ply open, 1.5-ply chance-backup on tight/late!
                tight_or_late = (b_emp <= 4) | (b_sum >= 20480)
                q_tch = teacher.eval_q_moves(
                    b_rows, after_rows, rewards, valid,
                    torch.where(tight_or_late, torch.zeros_like(b_emp), b_emp),
                    max_tight_1_5ply=128,
                )
                q_best, best_d = q_tch.max(dim=1)
                vz = valid.nonzero(as_tuple=False)
                a_leg_rows = after_rows[vz[:, 0], vz[:, 1]]
                _, a_leg_sum, _ = tables.board_stats(a_leg_rows)
                q_leg = q_tch[vz[:, 0], vz[:, 1]]

                # VHT2-continuous merge-invariant logit target:
                # Healthy 0 -> +1.80 (p=0.858, l=-0.153), Healthy 28.6k -> +2.15 (p=0.896, l=-0.110),
                # STRICTLY below healthy VHT2 (-0.03..-0.07) so play_omega eagerly enters VHT2!
                v_ref_b = teacher.v_ref_for_sum(b_sum)[vz[:, 0]]
                base_logit = 1.80 + 0.35 * (a_leg_sum.float() / 28672.0)
                logit_tgt_leg = (base_logit + (q_leg - v_ref_b) / 35000.0).clamp(min=-14.0, max=2.65)

                q_logit_tgt = torch.full((B_cur, 4), -1e9, device=dev, dtype=torch.float32)
                q_logit_tgt[vz[:, 0], vz[:, 1]] = logit_tgt_leg
                a_leg_g = tables.rows_to_grid(a_leg_rows)

            # Single pure-AFTERSTATE forward pass (3x faster, zero random-spawn noise!)
            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                a_lin, a_mlp, a_sv = model.forward_parts(a_leg_g)
            a_rl_f = (a_lin + a_mlp).float()
            a_mlp_f = a_mlp.float()
            a_sv_f = a_sv.float()

            tgt_aux_leg = (q_leg - rewards[vz[:, 0], vz[:, 1]].float()) * 1e-4
            loss_aux = F.smooth_l1_loss(a_sv_f, tgt_aux_leg, beta=0.5)

            q_pred = torch.full((B_cur, 4), -1e9, device=dev, dtype=torch.float32)
            q_pred[vz[:, 0], vz[:, 1]] = a_rl_f
            with torch.no_grad():
                top1_acc += float((q_pred.argmax(dim=1) == best_d).float().mean().item())
                n_top1 += 1

            is_pre28_leg = a_leg_sum < 28672
            if args.freeze_lin6:
                # Frozen-lin6 residual mode: keep mlp_logit tiny & clean on <28.6k (ZERO hash-collision noise
                # corrupting exact 2-stage lin6!) while refining ranking on tight/16k+ boards & aux_score!
                loss_mlp_reg = (
                    (a_mlp_f[is_pre28_leg] ** 2).mean()
                    if is_pre28_leg.any()
                    else torch.zeros((), device=dev)
                )
                q_rel = torch.where(valid, q_tch - q_best.unsqueeze(1), torch.full_like(q_tch, -1e9))
                p_tgt_l = F.softmax(q_rel / 2000.0, dim=-1)
                log_p_l = F.log_softmax(q_pred * 18.0, dim=-1)
                loss_rank = -(p_tgt_l * torch.where(valid, log_p_l, torch.zeros_like(log_p_l))).sum(dim=-1).mean()
                dag_weight = 1.0 if not in_phase_b else 0.55
                total_loss = total_loss + dag_weight * (
                    0.25 * loss_aux
                    + args.mlp_reg_pre28 * loss_mlp_reg
                    + 1.5 * loss_rank
                )
            else:
                q_rel = torch.where(valid, q_tch - q_best.unsqueeze(1), torch.full_like(q_tch, -1e9))
                p_tgt_l = F.softmax(q_rel / 2000.0, dim=-1)
                log_p_l = F.log_softmax(q_pred * 18.0, dim=-1)
                loss_rank = -(p_tgt_l * torch.where(valid, log_p_l, torch.zeros_like(log_p_l))).sum(dim=-1).mean()

                loss_abs = (
                    F.smooth_l1_loss(a_rl_f[is_pre28_leg], logit_tgt_leg[is_pre28_leg], beta=0.20)
                    if is_pre28_leg.any()
                    else torch.zeros((), device=dev)
                )
                ar = torch.arange(B_cur, device=dev)
                is_pre28_b = b_sum < 28672
                valid_pre28 = valid & is_pre28_b.unsqueeze(1)
                if valid_pre28.any():
                    adv_pred = (q_pred - q_pred[ar, best_d].unsqueeze(1))[valid_pre28]
                    adv_tgt = (q_logit_tgt - q_logit_tgt[ar, best_d].unsqueeze(1))[valid_pre28]
                    loss_adv = F.smooth_l1_loss(adv_pred, adv_tgt, beta=0.12)
                else:
                    loss_adv = torch.zeros((), device=dev)

                dag_weight = 1.0 if not in_phase_b else 0.55
                total_loss = total_loss + dag_weight * (
                    0.20 * loss_aux
                    + 2.0 * loss_abs
                    + 3.5 * loss_adv
                    + 6.0 * loss_rank
                )

        # ---- (2b) Dedicated 5.5 GB f94 Stage-1 (75% 16K..28.6K + 25% 8K..16K) Snake Supervision EVERY STEP! ----
        if f94_16k_idx is not None and f94_boards_gpu is not None and f94_vals_gpu is not None:
            bf94 = 512 if not in_phase_b else 256
            with torch.no_grad():
                if f94_8k_idx is not None:
                    n16 = (bf94 * 3) // 4
                    n8 = bf94 - n16
                    fsel = torch.cat([
                        f94_16k_idx[torch.randint(0, f94_16k_idx.shape[0], (n16,), device=dev)],
                        f94_8k_idx[torch.randint(0, f94_8k_idx.shape[0], (n8,), device=dev)],
                    ], dim=0)
                else:
                    fsel = f94_16k_idx[torch.randint(0, f94_16k_idx.shape[0], (bf94,), device=dev)]
                fb_rows = unpack_u64_to_rows(f94_boards_gpu[fsel])
                fv_tgt = f94_vals_gpu[fsel] * 100.0  # raw f94 remaining score points
                fafter, frew, fvalid = tables.all_4_moves(fb_rows)
                fvalid = fvalid & torch.isfinite(fv_tgt)
                fhas = fvalid.any(dim=1)
                fb_rows = fb_rows[fhas]
                fafter = fafter[fhas]
                frew = frew[fhas]
                fvalid = fvalid[fhas]
                fv_tgt = fv_tgt[fhas]
                Bf94 = fb_rows.shape[0]
                fq_tgt = torch.where(fvalid, frew.float() + torch.nan_to_num(fv_tgt, nan=0.0), torch.full_like(fv_tgt, -1e9))
                fq_best, fbest_d = fq_tgt.max(dim=1)
                fvz = fvalid.nonzero(as_tuple=False)
                fa_rows = fafter[fvz[:, 0], fvz[:, 1]]
                fa_g = tables.rows_to_grid(fa_rows)

            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                fa_rl, _, _ = model.forward_with_logit(fa_g)
            fq_pred = torch.full((Bf94, 4), -1e9, device=dev, dtype=torch.float32)
            fq_pred[fvz[:, 0], fvz[:, 1]] = fa_rl.float()
            with torch.no_grad():
                top1_f94_acc += float((fq_pred.argmax(dim=1) == fbest_d).float().mean().item())
                n_top1_f94 += 1

            fq_rel = torch.where(fvalid, fq_tgt - fq_best.unsqueeze(1), torch.full_like(fq_tgt, -1e9))
            fp_tgt = F.softmax(fq_rel / 2000.0, dim=-1)
            flog_p = F.log_softmax(fq_pred * 18.0, dim=-1)
            loss_f94_rank = -(fp_tgt * torch.where(fvalid, flog_p, torch.zeros_like(flog_p))).sum(dim=-1).mean()
            far = torch.arange(Bf94, device=dev)
            fadv_p = (fq_pred - fq_pred[far, fbest_d].unsqueeze(1))[fvalid]
            fadv_t = (fq_rel / 35000.0).clamp(min=-14.0, max=0.0)[fvalid]
            loss_f94_adv = F.smooth_l1_loss(fadv_p, fadv_t, beta=0.12)
            f94_w = (0.35 if args.freeze_lin6 else 1.0) * (1.0 if not in_phase_b else 0.50)
            total_loss = total_loss + f94_w * (3.0 * loss_f94_adv + 5.0 * loss_f94_rank)

        # ---- (3) Phase B: Exact Cole-Hopf 1.5/2.5-Ply AFTERSTATE Quotient-DAG Sibling FVI Polish ----
        loss_fvi_val = 0.0
        if in_phase_b:
            if step == warm_steps + 1:
                ema_model.load_state_dict(model.state_dict())
                print(f"  === Entering Phase B (Exact Cole-Hopf 1.5/2.5-Ply AFTERSTATE FVI Polish) at step {step} ===", flush=True)

            with torch.no_grad():
                _, p_sum, p_emp = tables.board_stats(pool_rows)
                weights = torch.where((p_emp <= 4) | (p_sum >= 16384), 8.0, 0.5) + torch.where(p_sum >= 28672, 16.0, 0.0)
                sel = torch.multinomial(weights, args.fvi_batch, replacement=False)
                s_rows = pool_rows[sel]
                s_after, _, s_valid = tables.all_4_moves(s_rows)
                s_has = s_valid.any(dim=1)
                s_rows = s_rows[s_has]
                s_after = s_after[s_has]
                s_valid = s_valid[s_has]
                _, s_sum, s_emp = tables.board_stats(s_rows)
                Bf = s_rows.shape[0]

                svz = s_valid.nonzero(as_tuple=False)
                sa_rows = s_after[svz[:, 0], svz[:, 1]]
                # Use 2.5-ply Cole-Hopf LSE on up to 24 tight/late boards, 1.5-ply on the rest!
                deep_b = (s_emp <= 3) | (s_sum >= 24576)
                deep_idx = deep_b.nonzero(as_tuple=False).squeeze(1)[:24]
                is_deep_parent = torch.zeros((Bf,), dtype=torch.bool, device=dev)
                if deep_idx.numel() > 0:
                    is_deep_parent[deep_idx] = True
                is_deep_move = is_deep_parent[svz[:, 0]]

                a_tgt_all = torch.empty((sa_rows.shape[0],), dtype=torch.float32, device=dev)
                if (~is_deep_move).any():
                    m1 = (~is_deep_move).nonzero(as_tuple=False).squeeze(1)
                    a_tgt_all[m1] = cole_hopf_lse_backup_gpu(sa_rows[m1], tables, vht, ema_model, depth=1, vht_min_sum=args.vht2_min_sum)
                if is_deep_move.any():
                    m2 = is_deep_move.nonzero(as_tuple=False).squeeze(1)
                    a_tgt_all[m2] = cole_hopf_lse_backup_gpu(sa_rows[m2], tables, vht, ema_model, depth=2, vht_min_sum=args.vht2_min_sum)

                q_tgt_fvi = torch.full((Bf, 4), L_FLOOR, dtype=torch.float32, device=dev)
                q_tgt_fvi[svz[:, 0], svz[:, 1]] = a_tgt_all
                best_fvi = q_tgt_fvi.argmax(dim=1)

            # Regress SymNGP-v2 AFTERSTATE log_survival directly onto exact Cole-Hopf LSE targets!
            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                a_pred_fvi, _ = model(tables.rows_to_grid(sa_rows))
            a_pred_f = a_pred_fvi.float()
            loss_fvi_abs = F.smooth_l1_loss(a_pred_f, a_tgt_all, beta=0.12)

            qp_f = torch.full((Bf, 4), L_FLOOR, dtype=torch.float32, device=dev)
            qp_f[svz[:, 0], svz[:, 1]] = a_pred_f
            ar_f = torch.arange(Bf, device=dev)
            adv_pf = (qp_f - qp_f[ar_f, best_fvi].unsqueeze(1))[s_valid]
            adv_tf = (q_tgt_fvi - q_tgt_fvi[ar_f, best_fvi].unsqueeze(1))[s_valid]
            loss_fvi_adv = F.smooth_l1_loss(adv_pf, adv_tf, beta=0.08)

            loss_fvi = 1.5 * loss_fvi_abs + 3.0 * loss_fvi_adv
            total_loss = total_loss + loss_fvi
            loss_fvi_val = float(loss_fvi.item())

        total_loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 3.0)
        opt.step()
        if args.freeze_lin6:
            with torch.no_grad():
                model.out_head.bias.data[0] = init_head_b0

        if in_phase_b:
            _update_ema(ema_model, model, tau=0.997)

        loss_acc += float(total_loss.item())
        vht_acc += float(loss_vht.item())
        fvi_acc += loss_fvi_val
        n_log += 1

        if step % max(1, args.log_every) == 0 or step == args.steps:
            phase = "B-FVI" if in_phase_b else "A-DAG"
            t1_str = f"dag={100.0 * top1_acc / max(1, n_top1):.2f}%" if n_top1 > 0 else "dag=n/a"
            t1f_str = f"f94_16k={100.0 * top1_f94_acc / max(1, n_top1_f94):.2f}%" if n_top1_f94 > 0 else "f94=n/a"
            print(
                f"step {step:5d}/{args.steps} [{phase}] | {time.time() - t_tr:6.1f}s | "
                f"{t1_str} {t1f_str} | tot={loss_acc / n_log:.4f} vht={vht_acc / n_log:.4f} fvi={fvi_acc / n_log:.4f}",
                flush=True,
            )
            loss_acc = vht_acc = fvi_acc = top1_acc = top1_f94_acc = 0.0
            n_log = n_top1 = n_top1_f94 = 0

        if step % args.eval_every == 0 or step == args.steps:
            ev = evaluate_model(
                model, tables, vht, vht_cb, vht_ls,
                n_games=args.eval_games,
                vht_min_sum=args.vht2_min_sum,
            )
            print(
                f"  >>> [EVAL step {step}] VHT2 MAE={ev['vht_mae']:.4f} r={ev['vht_r']:.4f} | "
                f"h4={ev['h4_l']:.3f} m4={ev['margin4']:+.3f} m3={ev['margin3']:+.3f} | "
                f"msum={ev['mean_msum']:.0f} P(8k)={100*ev['p8192']:.1f}% P(16k)={100*ev['p16384']:.1f}% "
                f"P(28.6k)={100*ev['p28672']:.1f}% VHT_hit={100*ev['vht_hit']:.1f}% (P_vht={100*ev['p_vht']:.1f}%)",
                flush=True,
            )
            ckpt_path = ckpt_dir / f"symngp_v2_step{step}.pt"
            torch.save({"step": step, "model": model.state_dict(), "eval": ev, "args": vars(args)}, ckpt_path)
            score = ev["p_vht"] * 120.0 + ev["p28672"] * 40.0 + ev["p16384"] * 10.0 - ev["vht_mae"] * 8.0 + min(ev["margin4"], 3.0) * 0.5
            if score >= best_score or step == args.steps:
                if score >= best_score:
                    best_score = score
                    save_sngp(model, out_path)
                    print(f"  >>> Saved new BEST SNGP -> {out_path} (score={score:.3f})", flush=True)
                elif not out_path.is_file():
                    save_sngp(model, out_path)
                    print(f"  >>> Saved final SNGP -> {out_path}", flush=True)

    print(f"train_colehopf_fvi COMPLETE in {time.time() - t0:.1f}s -> {out_path}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

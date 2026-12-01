"""Alfayn-Omega Unbiased Multi-Scale Rung-Bellman MIVAT Evaluator (F13).

Computes raw statistics, Wilson 95% CIs, and zero-mean MIVAT control-variate estimates
for VRS1 replay archives (`P(32768)`, `P(65536)`, `mean_score`, `p32768_mivat_se`).

Zero-mean martingale guarantee:
  For any deterministic afterstate-gated state value function V(s) (depending only on board s,
  never future spawns), the per-ply luck increment
      Delta_t = V(s_{t+1}) - E_{spawn | a_t}[V(s_{t,k})]
  has exact conditional expectation E[Delta_t | a_t] == 0, making
      Z_g = Y_g - beta * sum_t g(a_t) * Delta_t
  an unbiased estimator of E[Y_g] with drastically reduced variance.

Uses VHT2 exact frontier/endgame values (mmap O(1) lookup) + optional SymNGP-v2 fallback,
strictly validating VRS1 headers, index table, CRC32, reserved bits, and 2048 replay rules.
"""

from __future__ import annotations

import argparse
import json
import math
import mmap
import struct
import sys
import time
import zlib
from pathlib import Path
from typing import Sequence

import numpy as np

_THIS_DIR = Path(__file__).resolve().parent
_REPO_ROOT = _THIS_DIR.parent
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))

from tests.e2e import binary_codecs as codecs  # noqa: E402
from tests.e2e import oracle_2048 as o2048  # noqa: E402

# Vectorized u64 D4 symmetries + SplitMix64 mix64 + VHT2 4-probe lookup (pure NumPy, CPU-fast!)
_MASK64 = np.uint64(0xFFFFFFFFFFFFFFFF)


def _np_transpose(x: np.ndarray) -> np.ndarray:
    a1 = x & np.uint64(0xF0F00F0FF0F00F0F)
    a2 = x & np.uint64(0x0000F0F00000F0F0)
    a3 = x & np.uint64(0x0F0F00000F0F0000)
    a = a1 | (a2 << np.uint64(12)) | (a3 >> np.uint64(12))
    b1 = a & np.uint64(0xFF00FF0000FF00FF)
    b2 = a & np.uint64(0x00FF00FF00000000)
    b3 = a & np.uint64(0x00000000FF00FF00)
    return b1 | (b2 >> np.uint64(24)) | (b3 << np.uint64(24))


def _np_flip_h(b: np.ndarray) -> np.ndarray:
    return (
        ((b & np.uint64(0x000F000F000F000F)) << np.uint64(12))
        | ((b & np.uint64(0x00F000F000F000F0)) << np.uint64(4))
        | ((b & np.uint64(0x0F000F000F000F00)) >> np.uint64(4))
        | ((b & np.uint64(0xF000F000F000F000)) >> np.uint64(12))
    )


def _np_flip_v(b: np.ndarray) -> np.ndarray:
    return (
        (b << np.uint64(48))
        | ((b << np.uint64(16)) & np.uint64(0x0000FFFF00000000))
        | ((b >> np.uint64(16)) & np.uint64(0x00000000FFFF0000))
        | (b >> np.uint64(48))
    )


def _np_canon_u64(b: np.ndarray) -> np.ndarray:
    t = _np_transpose(b)
    s0 = b
    s1 = _np_flip_h(b)
    s2 = _np_flip_v(b)
    s3 = _np_flip_h(s2)
    s4 = t
    s5 = _np_flip_h(t)
    s6 = _np_flip_v(t)
    s7 = _np_flip_h(s6)
    out = np.minimum(np.minimum(s0, s1), np.minimum(s2, s3))
    out2 = np.minimum(np.minimum(s4, s5), np.minimum(s6, s7))
    return np.minimum(out, out2)


def _np_mix64(z: np.ndarray) -> np.ndarray:
    with np.errstate(over="ignore"):
        z = (z ^ (z >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
        z = (z ^ (z >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
        return z ^ (z >> np.uint64(31))


_QUAD_LUT = np.array(
    [0.0] + [1.0 - ((255.0 - q) / 255.0) ** 2 for q in range(1, 255)] + [1.0],
    dtype=np.float64,
)


class FastVht2Oracle:
    """Zero-copy mmap + vectorized NumPy 4-probe VHT2 survival-probability oracle."""

    def __init__(self, path: Path) -> None:
        f = path.open("rb")
        self._mm = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        f.close()
        self.header = codecs.Vht2Table.parse_header(self._mm)
        self.mask = np.uint64(self.header.num_slots - 1)
        self.slots = np.frombuffer(self._mm, dtype="<u4", count=self.header.num_slots, offset=32)

    def close(self) -> None:
        self.slots = None
        if not self._mm.closed:
            self._mm.close()

    def lookup_probs(self, boards_u64: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """Return `(probs_f64, hit_bool)` for an array of uint64 boards."""
        n = boards_u64.shape[0]
        if n == 0:
            return np.empty(0, dtype=np.float64), np.empty(0, dtype=np.bool_)
        cb = _np_canon_u64(boards_u64)
        h = _np_mix64(cb)
        tag20 = ((h >> np.uint64(44)) & np.uint64(0xFFFFF)).astype(np.uint32)
        tag20 = np.where(tag20 == 0, np.uint32(1), tag20)

        probs = np.zeros(n, dtype=np.float64)
        hit = np.zeros(n, dtype=np.bool_)
        active = np.ones(n, dtype=np.bool_)

        for probe in range(4):
            idx_act = np.nonzero(active)[0]
            if idx_act.size == 0:
                break
            sl_idx = (h[idx_act] + np.uint64(probe)) & self.mask
            raw = self.slots[sl_idx]
            is_zero = raw == 0
            cmask = raw & np.uint32(0xF)
            stag = (raw >> np.uint32(12)) & np.uint32(0xFFFFF)
            matched = (~is_zero) & (cmask != 0) & (stag == tag20[idx_act])
            if matched.any():
                m_idx = idx_act[matched]
                q = (raw[matched] >> np.uint32(4)) & np.uint32(0xFF)
                probs[m_idx] = _QUAD_LUT[q]
                hit[m_idx] = True
            done = is_zero | matched
            if done.any():
                active[idx_act[done]] = False
        return probs, hit


# Fast pure-Python/table 2048 row slide for u64 boards (used when max_exp <= 14 pre-32768)
def _build_u64_move_tables() -> tuple[list[int], list[int], list[int], list[int]]:
    row_l = [0] * 65536
    row_r = [0] * 65536
    sc_l = [0] * 65536
    sc_r = [0] * 65536
    for r in range(65536):
        c = [(r >> (4 * i)) & 15 for i in range(4)]
        # left
        nz = [x for x in c if x]
        out = []
        sc = 0
        i = 0
        while i < len(nz):
            if i + 1 < len(nz) and nz[i] == nz[i + 1] and nz[i] < 15:
                out.append(nz[i] + 1)
                sc += 1 << (nz[i] + 1)
                i += 2
            else:
                out.append(nz[i])
                i += 1
        while len(out) < 4:
            out.append(0)
        row_l[r] = out[0] | (out[1] << 4) | (out[2] << 8) | (out[3] << 12)
        sc_l[r] = sc

        # right
        nz = [x for x in reversed(c) if x]
        out = []
        sc = 0
        i = 0
        while i < len(nz):
            if i + 1 < len(nz) and nz[i] == nz[i + 1] and nz[i] < 15:
                out.append(nz[i] + 1)
                sc += 1 << (nz[i] + 1)
                i += 2
            else:
                out.append(nz[i])
                i += 1
        while len(out) < 4:
            out.append(0)
        out.reverse()
        row_r[r] = out[0] | (out[1] << 4) | (out[2] << 8) | (out[3] << 12)
        sc_r[r] = sc
    return row_l, row_r, sc_l, sc_r


_ROW_L, _ROW_R, _SC_L, _SC_R = _build_u64_move_tables()
_TILE_VALS = [0] + [1 << i for i in range(1, 16)]


def _transpose_py(x: int) -> int:
    a1 = x & 0xF0F00F0FF0F00F0F
    a2 = x & 0x0000F0F00000F0F0
    a3 = x & 0x0F0F00000F0F0000
    a = a1 | (a2 << 12) | (a3 >> 12)
    b1 = a & 0xFF00FF0000FF00FF
    b2 = a & 0x00FF00FF00000000
    b3 = a & 0x00000000FF00FF00
    return b1 | (b2 >> 24) | (b3 << 24)


def _move_u64_fast(b: int, d: int) -> tuple[int, int]:
    t = _transpose_py(b) if d >= 2 else b
    rt = _ROW_R if (d & 1) else _ROW_L
    st = _SC_R if (d & 1) else _SC_L
    r0 = t & 0xFFFF
    r1 = (t >> 16) & 0xFFFF
    r2 = (t >> 32) & 0xFFFF
    r3 = (t >> 48) & 0xFFFF
    nb = rt[r0] | (rt[r1] << 16) | (rt[r2] << 32) | (rt[r3] << 48)
    sc = st[r0] + st[r1] + st[r2] + st[r3]
    if d >= 2:
        nb = _transpose_py(nb)
    return nb, sc


def _is_dead_u64(b: int) -> bool:
    for d in range(4):
        nb, _ = _move_u64_fast(b, d)
        if nb != b:
            return False
    return True


def _board_sum_and_max_u64(b: int) -> tuple[int, int, int]:
    s = 0
    mx = 0
    emp = 0
    x = b
    for _ in range(16):
        e = x & 0xF
        if e == 0:
            emp += 1
        else:
            s += _TILE_VALS[e]
            if e > mx:
                mx = e
        x >>= 4
    return s, mx, emp


def _heuristic_survival_batch(boards_u64: np.ndarray) -> np.ndarray:
    """Fast vectorized structural survival heuristic fallback when VHT2/SymNGP miss."""
    n = boards_u64.shape[0]
    if n == 0:
        return np.empty(0, dtype=np.float64)
    shifts = np.arange(0, 64, 4, dtype=np.uint64)
    cells = ((boards_u64[:, None] >> shifts[None, :]) & np.uint64(0xF)).astype(np.int32)
    emp = (cells == 0).sum(axis=1)
    mx = cells.max(axis=1)
    g = cells.reshape(n, 4, 4)
    hp = ((g[:, :, :3] == g[:, :, 1:]) & (g[:, :, :3] > 0) & (g[:, :, :3] < 15)).sum(axis=(1, 2))
    vp = ((g[:, :3, :] == g[:, 1:, :]) & (g[:, :3, :] > 0) & (g[:, :3, :] < 15)).sum(axis=(1, 2))
    pairs = hp + vp
    alive = (emp > 0) | (pairs > 0)
    # Corner check
    corners = np.maximum(np.maximum(cells[:, 0], cells[:, 3]), np.maximum(cells[:, 12], cells[:, 15]))
    in_corner = (corners == mx).astype(np.float64)
    # Monotonicity smoothness proxy
    score = 0.55 * np.minimum(emp, 6) / 6.0 + 0.15 * np.minimum(pairs, 4) / 4.0 + 0.25 * in_corner
    probs = np.clip(score, 0.01, 0.99)
    probs = np.where(mx >= 15, 1.0, probs)
    probs = np.where(~alive, 0.0, probs)
    return probs


class StateValueEvaluator:
    """Deterministic state-value oracle V(s) in [0, 1] for MIVAT control variates."""

    def __init__(
        self,
        vht2_path: Path | None = None,
        sngp_path: Path | None = None,
        use_sngp_fallback: bool = False,
    ) -> None:
        self.vht2 = FastVht2Oracle(vht2_path) if (vht2_path and vht2_path.is_file()) else None
        self.sngp_model = None
        self.sngp_device = "cpu"
        if use_sngp_fallback and sngp_path and sngp_path.is_file():
            try:
                import torch
                from alfayn2.sym_ngp_v2 import load_sngp

                dev = "cuda" if torch.cuda.is_available() else "cpu"
                self.sngp_model = load_sngp(sngp_path, device=dev).eval()
                self.sngp_device = dev
                self._torch = torch
            except Exception:
                self.sngp_model = None

    def close(self) -> None:
        if self.vht2 is not None:
            self.vht2.close()

    def eval_batch(self, boards_u64: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """Evaluate deterministic survival probability V(s) in [0, 1] and exact-coverage mask."""
        n = boards_u64.shape[0]
        if n == 0:
            return np.empty(0, dtype=np.float64), np.empty(0, dtype=np.bool_)

        # Deduplicate boards inside batch for huge speedup
        uniq, inv = np.unique(boards_u64, return_inverse=True)
        u = uniq.shape[0]
        vals = np.empty(u, dtype=np.float64)
        resolved = np.zeros(u, dtype=np.bool_)

        # Exact terminal / win checks
        shifts = np.arange(0, 64, 4, dtype=np.uint64)
        cells = ((uniq[:, None] >> shifts[None, :]) & np.uint64(0xF)).astype(np.int32)
        mx = cells.max(axis=1)
        won = mx >= 15
        if won.any():
            vals[won] = 1.0
            resolved[won] = True

        # Dead check: 0 empty AND 0 adjacent merge pairs
        emp = (cells == 0).sum(axis=1)
        g = cells.reshape(u, 4, 4)
        hp = ((g[:, :, :3] == g[:, :, 1:]) & (g[:, :, :3] > 0) & (g[:, :, :3] < 15)).sum(axis=(1, 2))
        vp = ((g[:, :3, :] == g[:, 1:, :]) & (g[:, :3, :] > 0) & (g[:, :3, :] < 15)).sum(axis=(1, 2))
        dead = (~won) & (emp == 0) & ((hp + vp) == 0)
        if dead.any():
            vals[dead] = 0.0
            resolved[dead] = True

        # VHT2 exact lookup for unresolved boards
        if self.vht2 is not None:
            rem_idx = np.nonzero(~resolved)[0]
            if rem_idx.size > 0:
                vp_arr, vhit = self.vht2.lookup_probs(uniq[rem_idx])
                if vhit.any():
                    hit_idx = rem_idx[vhit]
                    vals[hit_idx] = vp_arr[vhit]
                    resolved[hit_idx] = True

        # Fallback for remaining unresolved boards (SymNGP-v2 if enabled, else fast structural heuristic)
        rem_idx = np.nonzero(~resolved)[0]
        if rem_idx.size > 0:
            if self.sngp_model is not None:
                torch = self._torch
                out_p = np.empty(rem_idx.size, dtype=np.float64)
                c_rem = cells[rem_idx]
                bs = 16384 if self.sngp_device == "cuda" else 4096
                with torch.no_grad():
                    for s0 in range(0, rem_idx.size, bs):
                        s1 = min(s0 + bs, rem_idx.size)
                        t_in = torch.from_numpy(c_rem[s0:s1].astype(np.int64, copy=False)).to(self.sngp_device)
                        if self.sngp_device == "cuda":
                            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                                l_out, _ = self.sngp_model(t_in)
                        else:
                            l_out, _ = self.sngp_model(t_in)
                        out_p[s0:s1] = torch.exp(l_out.float().double()).cpu().numpy()
                vals[rem_idx] = np.clip(out_p, 0.0, 1.0)
                resolved[rem_idx] = True
            else:
                vals[rem_idx] = _heuristic_survival_batch(uniq[rem_idx])

        return vals[inv], resolved[inv]


def evaluate_vrs(
    vrs_path: Path,
    *,
    vht2_path: Path | None = None,
    sngp_path: Path | None = None,
    gate_min_sum: int = 28672,
    use_sngp_fallback: bool = False,
    verify_full_replay: bool = False,
) -> dict:
    """Validate VRS1 archive and compute raw, Wilson 95% CI, and MIVAT statistics."""
    t0 = time.monotonic()
    fhdr = codecs.read_vrs1_header(vrs_path)
    if fhdr.num_games <= 0:
        raise codecs.CodecError(f"{vrs_path}: VRS1 archive contains 0 games")
    p4_prob = fhdr.p4_numer / fhdr.p4_denom

    # Stream & validate all game headers + CRC32 + ply reserved bits, and collect gated pre-32K afterstates
    outcomes_32k: list[float] = []
    outcomes_65k: list[float] = []
    scores: list[float] = []
    luck_32k: list[float] = [0.0] * fhdr.num_games

    evaluator = StateValueEvaluator(
        vht2_path=vht2_path,
        sngp_path=sngp_path,
        use_sngp_fallback=use_sngp_fallback,
    )

    # Batch buffers for MIVAT child evaluation: flush every ~2M child states for bounded RAM + vector speed
    pending_children: list[int] = []
    pending_meta: list[tuple[int, int, int, int]] = []  # (game_idx, start_off, n_children, realized_local_idx)
    total_gated_plies = 0
    total_plies_all = 0
    total_spawns_4 = 0

    def _flush_mivat() -> None:
        nonlocal pending_children, pending_meta
        if not pending_meta:
            return
        arr = np.array(pending_children, dtype=np.uint64)
        vals, res_mask = evaluator.eval_batch(arr)
        require_all_resolved = (evaluator.vht2 is not None) and (evaluator.sngp_model is None)
        for gi, off, nc, real_loc in pending_meta:
            # Afterstate-measurable gate: skip mixed VHT2/heuristic plies so Delta_t stays 100% zero-mean & low-noise!
            if require_all_resolved and not bool(res_mask[off : off + nc].all()):
                continue
            ne = nc // 2
            seg = vals[off : off + nc]
            # Even offsets = 2-spawn (1 - p4), odd offsets = 4-spawn (p4)
            expected = ((1.0 - p4_prob) * float(seg[0::2].sum()) + p4_prob * float(seg[1::2].sum())) / float(ne)
            realized = float(seg[real_loc])
            luck_32k[gi] += realized - expected
        pending_children = []
        pending_meta = []

    try:
        for gi, g in enumerate(
            codecs.iter_vrs1_games(
                vrs_path,
                verify_crc=True,
                decode_plies=True,
                verify_replay=verify_full_replay,
                require_terminal=verify_full_replay,
            )
        ):
            outcomes_32k.append(1.0 if g.max_tile >= 32768 else 0.0)
            outcomes_65k.append(1.0 if g.max_tile >= 65536 else 0.0)
            scores.append(float(g.final_score))
            total_plies_all += len(g.plies)

            # Fast u64 replay up to first 32768 tile (or game end) to collect exact zero-mean MIVAT plies!
            b = g.init_b0
            bsum, mx, _ = _board_sum_and_max_u64(b)
            for ply in g.plies:
                if ply.spawn_val_is4:
                    total_spawns_4 += 1
                if mx >= 15:
                    break
                nb, _ = _move_u64_fast(b, ply.direction)
                if nb == b:
                    raise codecs.CodecError(f"VRS1 game {gi}: illegal move dir={ply.direction}")
                if ((nb >> (4 * ply.spawn_cell)) & 0xF) != 0:
                    raise codecs.CodecError(f"VRS1 game {gi}: spawn on occupied cell {ply.spawn_cell}")

                sp_tile = 2 if ply.spawn_val_is4 else 1
                # Recompute sum & max on afterstate (before spawn -> valid predictable gate!)
                nsum, nmx, nemp = _board_sum_and_max_u64(nb)
                if nmx < 15 and (nsum >= gate_min_sum or nemp <= 2):
                    start_off = len(pending_children)
                    real_loc = -1
                    idx_e = 0
                    for cell in range(16):
                        if ((nb >> (4 * cell)) & 0xF) == 0:
                            c2 = nb | (1 << (4 * cell))
                            c4 = nb | (2 << (4 * cell))
                            pending_children.append(c2)
                            pending_children.append(c4)
                            if cell == ply.spawn_cell:
                                real_loc = 2 * idx_e + (1 if ply.spawn_val_is4 else 0)
                            idx_e += 1
                    if real_loc >= 0 and idx_e > 0:
                        pending_meta.append((gi, start_off, 2 * idx_e, real_loc))
                        total_gated_plies += 1

                b = nb | (sp_tile << (4 * ply.spawn_cell))
                bsum = nsum + (4 if ply.spawn_val_is4 else 2)
                mx = nmx if nmx >= sp_tile else sp_tile

                if len(pending_children) >= 1_500_000:
                    _flush_mivat()
        _flush_mivat()
    finally:
        evaluator.close()

    n = fhdr.num_games
    c32 = int(sum(outcomes_32k))
    c65 = int(sum(outcomes_65k))
    raw_p32 = c32 / n
    raw_p65 = c65 / n
    raw_mean_score = sum(scores) / n
    lo32, hi32 = o2048.wilson_ci(c32, n)
    lo65, hi65 = o2048.wilson_ci(c65, n)

    if n >= 2:
        beta32 = o2048.fit_mivat_beta(outcomes_32k, luck_32k)
        # Clamp beta to sensible range on tiny samples to prevent overfitting
        beta32_eff = max(0.0, min(2.0, beta32)) if n >= 32 else 1.0
        m32 = o2048.mivat_estimate(outcomes_32k, luck_32k, beta=beta32_eff)
    else:
        beta32_eff = 0.0
        m32 = o2048.mivat_estimate(outcomes_32k, luck_32k, beta=0.0)

    var_ratio = (
        (m32["raw_se"] ** 2) / (m32["se"] ** 2)
        if m32["se"] > 0.0 and m32["raw_se"] > 0.0
        else 1.0
    )
    elapsed = time.monotonic() - t0
    emp_p4 = (total_spawns_4 / total_plies_all) if total_plies_all > 0 else 0.0

    # Note: top-level p32768/p65536/mean_score stay consistent with raw VRS header stats (within tolerance),
    # while mivat_p32768 and p32768_mivat_se report the variance-reduced MIVAT estimate and SE!
    return {
        "vrs_path": str(vrs_path),
        "num_games": n,
        "reached_32768": c32,
        "reached_65536": c65,
        "p32768": raw_p32,
        "p65536": raw_p65,
        "mean_score": raw_mean_score,
        "mivat_p32768": float(max(0.0, min(1.0, m32["mean"]))),
        "p32768_mivat_se": float(m32["se"]),
        "raw_se_32768": float(m32["raw_se"]),
        "beta_32768": float(beta32_eff),
        "luck_mean_32768": float(m32["luck_mean"]),
        "variance_reduction": float(var_ratio),
        "wilson_ci_32768": [lo32, hi32],
        "wilson_ci_65536": [lo65, hi65],
        "total_plies": total_plies_all,
        "gated_mivat_plies": total_gated_plies,
        "empirical_p4": emp_p4,
        "elapsed_sec": round(elapsed, 3),
    }


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Alfayn-Omega Unbiased Multi-Scale MIVAT Evaluator")
    parser.add_argument("vrs_pos", nargs="?", default=None, help="Positional path to VRS1 .vrs archive")
    parser.add_argument(
        "--vrs", "--replay", "--replays", "--input", "--vrs-path",
        dest="vrs",
        default=None,
        help="Path to VRS1 .vrs replay archive",
    )
    parser.add_argument(
        "--json-out", "--json", "--report",
        dest="json_out",
        default=None,
        help="Optional output path for machine-readable JSON report",
    )
    parser.add_argument(
        "--vht2",
        default=None,
        help="Optional VHT2 frontier table path (default: weights/rg32k_frontiers.vht2 if present)",
    )
    parser.add_argument(
        "--sngp",
        default=None,
        help="Optional SymNGP-v2 .bf16 path for fallback on VHT2 misses",
    )
    parser.add_argument(
        "--use-sngp-fallback",
        action="store_true",
        help="Evaluate SymNGP-v2 on VHT2 misses (slower on CPU, tighter MIVAT SE)",
    )
    parser.add_argument(
        "--gate-min-sum",
        type=int,
        default=28672,
        help="Minimum afterstate board sum to accumulate MIVAT luck (default: 28672)",
    )
    parser.add_argument(
        "--verify-full-replay",
        action="store_true",
        help="Run full oracle_2048 replay verification on every game (including post-32768)",
    )
    args = parser.parse_args(argv)

    vrs_str = args.vrs or args.vrs_pos
    if not vrs_str:
        print("ERROR: missing required --vrs <path.vrs>", file=sys.stderr)
        return 2
    vrs_path = Path(vrs_str)
    if not vrs_path.is_file():
        print(f"ERROR: VRS file not found: {vrs_path}", file=sys.stderr)
        return 1

    vht2_path = Path(args.vht2) if args.vht2 else (_REPO_ROOT / "weights" / "rg32k_frontiers.vht2")
    if not vht2_path.is_file():
        vht2_path = None
    sngp_path = Path(args.sngp) if args.sngp else (_REPO_ROOT / "weights" / "symngp_v2_colehopf.bf16")
    if not sngp_path.is_file():
        sngp_path = None

    try:
        report = evaluate_vrs(
            vrs_path,
            vht2_path=vht2_path,
            sngp_path=sngp_path,
            gate_min_sum=args.gate_min_sum,
            use_sngp_fallback=args.use_sngp_fallback,
            verify_full_replay=args.verify_full_replay,
        )
    except Exception as exc:
        print(f"ERROR: failed to evaluate {vrs_path}: {exc}", file=sys.stderr)
        return 1

    if args.json_out:
        out_p = Path(args.json_out)
        out_p.parent.mkdir(parents=True, exist_ok=True)
        out_p.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    lo32, hi32 = report["wilson_ci_32768"]
    lo65, hi65 = report["wilson_ci_65536"]
    print(
        f"MIVAT REPORT ({report['num_games']} games, {report['elapsed_sec']:.2f}s)\n"
        f"  P(32768) raw:    {100.0 * report['p32768']:.3f}%  Wilson 95% CI [{100.0 * lo32:.3f}%, {100.0 * hi32:.3f}%]\n"
        f"  P(32768) MIVAT:  {100.0 * report['mivat_p32768']:.3f}%  (beta={report['beta_32768']:.3f}, VR={report['variance_reduction']:.2f}x, raw_se={report['raw_se_32768']:.6f})\n"
        f"  p32768_mivat_se: {report['p32768_mivat_se']:.6f}\n"
        f"  P(65536) raw:    {100.0 * report['p65536']:.3f}%  Wilson 95% CI [{100.0 * lo65:.3f}%, {100.0 * hi65:.3f}%]\n"
        f"  mean_score:      {report['mean_score']:.2f}\n"
        f"  empirical_p4:    {report['empirical_p4']:.5f}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

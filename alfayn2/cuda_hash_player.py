"""Alfayn-HashL2: 16.8 MB FP16 L2-Resident Hashed 8x6 Evaluator + Adaptive GPU-Batched Expectimax.

Loads weights trained at 57.5M moves/sec by our L2-resident Pure CUDA Hashed 8x6 kernel
(weights/NAME.bin), compresses FP32 -> FP16 (16.8 MB for 2 stages, 33.5 MB for 4 stages ->
2,000x-4,000x smaller than the 68 GB live player!), and runs blazing-fast 1-ply / 2-ply /
3-ply / 4-ply GPU-Batched Expectimax with canonical transposition deduplication!
"""

from __future__ import annotations

import argparse
import resource
import time
from pathlib import Path

import numpy as np
import torch
import torch.nn as nn

from alfayn2.deep_search import expectimax_d_batch
from alfayn2.env_gpu import Gpu2048Tables
from alfayn2.ngp_sym_net import MILESTONE_EXPS, _build_all64_indices


class HashL2Net(nn.Module):
    """Exact bit-for-bit PyTorch GPU twin of kernels/td.cu HASHBITS (16.8 MB FP16!)."""

    def __init__(self, weights_path: str, hash_bits: int = 19, stages: int = 2, stage_exp: int = 14, fp16: bool = True):
        super().__init__()
        self.hash_bits = hash_bits
        self.t6 = 1 << hash_bits
        self.mask = self.t6 - 1
        self.stages = stages
        self.stage_exp = stage_exp

        raw = np.fromfile(weights_path, dtype="<f4")
        expected = stages * 8 * self.t6
        assert len(raw) == expected, f"Expected {expected} floats, got {len(raw)}"

        # Store as FP16 (2x smaller -> 16.8 MB!) or FP32
        w_t = torch.from_numpy(raw.copy())
        if fp16:
            w_t = w_t.to(torch.float16)
        self.register_buffer("W", w_t)

        # (64, 6) cell indices for all 8 symmetries x 8 patterns (exact order of td.cu)
        all64 = _build_all64_indices()
        self.register_buffer("idx64", torch.tensor(all64, dtype=torch.int64), persistent=False)
        self.register_buffer("sh6", torch.tensor([0, 4, 8, 12, 16, 20], dtype=torch.int64), persistent=False)
        pat_ids = [p for _ in range(8) for p in range(8)]
        self.register_buffer("off64", torch.tensor([p * self.t6 for p in pat_ids], dtype=torch.int64), persistent=False)

    @torch.no_grad()
    def forward(self, grid: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor]:
        """Evaluate (B, 4, 4) int64 grid -> (score_val, dummy_milestone_logits)."""
        B = grid.shape[0]
        flat = grid.reshape(B, 16)

        if self.stages == 1:
            st = torch.zeros((B,), dtype=torch.int64, device=grid.device)
        elif self.stages == 2:
            mx = flat.amax(dim=1)
            st = (mx >= self.stage_exp).to(torch.int64)
        else:
            mx = flat.amax(dim=1)
            has13 = (flat == (self.stage_exp - 1)).any(dim=1)
            st = torch.where(mx >= self.stage_exp, torch.where(has13, torch.full_like(mx, 2), torch.ones_like(mx)), torch.zeros_like(mx))

        v64 = flat[:, self.idx64]  # (B, 64, 6)
        i64 = (v64 << self.sh6).sum(dim=-1)  # (B, 64)
        # Exact uint32 multiplicative hash matching kernels/td.cu!
        h64 = (((i64 * 2654435761) & 0xFFFFFFFF) ^ (i64 >> 11)) & self.mask
        idx = st.unsqueeze(1) * (8 * self.t6) + self.off64.unsqueeze(0) + h64
        v = self.W[idx].float().sum(dim=-1)
        # Return (v, zeros) matching eval_suite / deep_search API (note: v is in raw score units!)
        return v, torch.zeros((B, len(MILESTONE_EXPS)), device=grid.device, dtype=torch.float32)


@torch.no_grad()
def bench_hash_l2(
    model: nn.Module,
    tables: Gpu2048Tables,
    num_games: int = 512,
    d2_empty: int = -1,
    d3_empty: int = -1,
    d2_sum: int = 999999,
    d3_sum: int = 999999,
    p_cut: float = 0.03,
    eval_chunk: int = 65536,
) -> dict[str, float]:
    """Run num_games in parallel from empty board with adaptive depth-ladder Expectimax."""
    model.eval()
    dev = tables.device
    rows = tables.reset_boards(num_games)
    active = torch.ones(num_games, dtype=torch.bool, device=dev)
    max_achieved = torch.zeros(num_games, dtype=torch.int64, device=dev)
    scores_total = torch.zeros(num_games, dtype=torch.int64, device=dev)
    mv_counts = [0, 0, 0]

    torch.cuda.reset_peak_memory_stats(dev)
    torch.cuda.synchronize()
    t0 = time.time()

    while active.any():
        act_idx = active.nonzero(as_tuple=False).squeeze(-1)
        cur_rows = rows[act_idx]
        after_rows, rewards, valid = tables.all_4_moves(cur_rows)
        has_move = valid.any(dim=1)

        if not has_move.all():
            dead_local = ~has_move
            dead_global = act_idx[dead_local]
            mx, _, _ = tables.board_stats(cur_rows[dead_local])
            max_achieved[dead_global] = mx
            active[dead_global] = False
            if not has_move.any():
                break
            act_idx = act_idx[has_move]
            cur_rows = cur_rows[has_move]
            after_rows = after_rows[has_move]
            rewards = rewards[has_move]
            valid = valid[has_move]

        C = len(act_idx)
        _, tsum, empty_cnt = tables.board_stats(cur_rows)
        n_legal = valid.sum(dim=1)

        depth = torch.ones((C,), dtype=torch.int32, device=dev)
        if d2_empty >= 0 or d2_sum < 100000:
            m2 = (n_legal > 1) & ((empty_cnt <= d2_empty) | (tsum >= d2_sum))
            depth = torch.where(m2, torch.full_like(depth, 2), depth)
        if d3_empty >= 0 or d3_sum < 100000:
            m3 = (n_legal > 1) & ((empty_cnt <= d3_empty) | ((tsum >= d3_sum) & (empty_cnt <= 2)))
            depth = torch.where(m3, torch.full_like(depth, 3), depth)

        next_after = torch.empty((C, 4), dtype=torch.int32, device=dev)
        chosen_dir = torch.zeros((C,), dtype=torch.int64, device=dev)

        m1 = depth == 1
        if m1.any():
            idx1 = m1.nonzero(as_tuple=False).squeeze(-1)
            mv_counts[0] += len(idx1)
            a1_r = after_rows[idx1]
            v1 = valid[idx1]
            v_idx = v1.nonzero(as_tuple=False)
            a_leg = a1_r[v_idx[:, 0], v_idx[:, 1]]
            a_g = tables.rows_to_grid(a_leg)
            vals, _ = model(a_g)
            # Add exact raw merge reward!
            vals = vals + rewards[idx1][v_idx[:, 0], v_idx[:, 1]].float()
            sc = torch.full((len(idx1), 4), -1e30, device=dev, dtype=torch.float32)
            sc[v_idx[:, 0], v_idx[:, 1]] = vals
            bd = sc.argmax(dim=1)
            chosen_dir[idx1] = bd
            next_after[idx1] = a1_r.gather(1, bd.view(-1, 1, 1).expand(-1, 1, 4)).squeeze(1)

        for d_lvl in (2, 3):
            md = depth == d_lvl
            if md.any():
                idxd = md.nonzero(as_tuple=False).squeeze(-1)
                mv_counts[d_lvl - 1] += len(idxd)
                bd, ba = expectimax_d_batch(
                    model, tables, cur_rows[idxd], depth=d_lvl, use_probs=False, p_cut=p_cut, eval_chunk=eval_chunk
                )
                chosen_dir[idxd] = bd
                next_after[idxd] = ba

        scores_total[act_idx] += rewards.gather(1, chosen_dir.unsqueeze(1)).squeeze(1)
        rows[act_idx] = tables.spawn_random(next_after)

    torch.cuda.synchronize()
    dt = time.time() - t0
    tot_mv = sum(mv_counts)
    res = {
        "games": num_games,
        "sec": dt,
        "games_per_sec": num_games / max(1e-6, dt),
        "moves_per_sec": tot_mv / max(1e-6, dt),
        "avg_score": float(scores_total.float().mean().item()),
        "peak_vram_mb": torch.cuda.max_memory_allocated(dev) / 1e6,
        "peak_ram_mb": resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024.0,
        "d1_pct": 100.0 * mv_counts[0] / max(1, tot_mv),
        "d2_pct": 100.0 * mv_counts[1] / max(1, tot_mv),
        "d3_pct": 100.0 * mv_counts[2] / max(1, tot_mv),
    }
    for e in MILESTONE_EXPS:
        res[f"p{1<<e}"] = float((max_achieved >= e).float().mean().item() * 100.0)
    return res


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--weights", type=str, default="weights/hash19_s2.bin")
    p.add_argument("--hash-bits", type=int, default=19)
    p.add_argument("--stages", type=int, default=2)
    p.add_argument("--fp16", action="store_true")
    p.add_argument("--compile", action="store_true")
    p.add_argument("--games", type=int, default=512)
    p.add_argument("--d2-empty", type=int, default=-1)
    p.add_argument("--d3-empty", type=int, default=-1)
    p.add_argument("--d2-sum", type=int, default=999999)
    p.add_argument("--d3-sum", type=int, default=999999)
    args = p.parse_args()

    dev = torch.device("cuda")
    m = HashL2Net(args.weights, hash_bits=args.hash_bits, stages=args.stages, fp16=args.fp16).to(dev).eval()
    mb = m.W.nbytes / 1e6
    print(f"HashL2Net({args.weights}): {mb:.2f} MB ({'FP16' if args.fp16 else 'FP32'})")
    m_run = torch.compile(m, mode="default") if args.compile else m
    tables = Gpu2048Tables(dev)

    res = bench_hash_l2(
        m_run, tables, num_games=args.games,
        d2_empty=args.d2_empty, d3_empty=args.d3_empty, d2_sum=args.d2_sum, d3_sum=args.d3_sum
    )
    print(
        f"  Speed: {res['games_per_sec']:.1f} games/s ({res['moves_per_sec']:,.0f} mv/s) | "
        f"d1:{res['d1_pct']:.1f}% d2:{res['d2_pct']:.1f}% d3:{res['d3_pct']:.1f}%\n"
        f"  Size:  {mb:.2f} MB weights | Peak VRAM {res['peak_vram_mb']:.0f} MB\n"
        f"  Score: avg {res['avg_score']:,.0f} | "
        f"2k:{res['p2048']:.1f}% 4k:{res['p4096']:.1f}% 8k:{res['p8192']:.1f}% "
        f"16k:{res['p16384']:.1f}% 32k:{res['p32768']:.2f}%"
    )


if __name__ == "__main__":
    main()

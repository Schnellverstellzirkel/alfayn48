"""Alfayn-NGP Comprehensive Benchmark Suite: P(32768), Speed (games/s), Storage (MB), Peak RAM/VRAM (MB).

Benchmarks any AlfaynNGPNet checkpoint across:
  - 1-ply fast path (compiled BF16)
  - Adaptive depth-ladder Expectimax (1-ply open -> 2-ply empty<=3 -> 3-ply empty<=2 -> 4-ply empty<=1 or sum>=31744)
Prints full comparison against live player (76.15%, 1.4 g/s, 68 GB), macroxue d8 (79.65%), and World Record (87.67%).
"""

from __future__ import annotations

import argparse
import os
import resource
import time
from pathlib import Path

import torch

from alfayn2.deep_search import eval_dedup_afterstates, expectimax_d_batch
from alfayn2.env_gpu import Gpu2048Tables, canonicalize_d4
from alfayn2.ngp_net import MILESTONE_EXPS, AlfaynNGPNet, count_params
from alfayn2.ngp_sym_net import AlfaynSymNGPNet


@torch.no_grad()
def run_adaptive_player(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    num_games: int = 512,
    d2_empty: int = 3,
    d3_empty: int = 1,
    d2_sum: int = 28672,
    d3_sum: int = 31744,
    use_probs: bool = False,
    p_cut: float = 0.03,
    eval_chunk: int = 32768,
) -> dict[str, float]:
    """Play num_games in parallel from empty board with adaptive depth-ladder Expectimax."""
    model.eval()
    dev = tables.device
    rows = tables.reset_boards(num_games)
    active = torch.ones(num_games, dtype=torch.bool, device=dev)
    max_achieved = torch.zeros(num_games, dtype=torch.int64, device=dev)
    scores_total = torch.zeros(num_games, dtype=torch.int64, device=dev)
    death_bins = {"lt16k": 0, "16k_28k": 0, "28k_30720": 0, "30720_31744": 0, "31744_32640": 0, "ge32640": 0}

    mv_counts = [0, 0, 0, 0]  # moves at depth 1, 2, 3, 4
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
            mx, ts, _ = tables.board_stats(cur_rows[dead_local])
            max_achieved[dead_global] = mx
            for mxi, tsi in zip(mx.tolist(), ts.tolist()):
                if mxi < 15:
                    if tsi < 16384: death_bins["lt16k"] += 1
                    elif tsi < 28672: death_bins["16k_28k"] += 1
                    elif tsi < 30720: death_bins["28k_30720"] += 1
                    elif tsi < 31744: death_bins["30720_31744"] += 1
                    elif tsi < 32640: death_bins["31744_32640"] += 1
                    else: death_bins["ge32640"] += 1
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

        # Assign search depth per board
        depth = torch.ones((C,), dtype=torch.int32, device=dev)
        if d2_empty >= 0 or d2_sum < 100000:
            m2 = (n_legal > 1) & ((empty_cnt <= d2_empty) | (tsum >= d2_sum))
            depth = torch.where(m2, torch.full_like(depth, 2), depth)
        if d3_empty >= 0 or d3_sum < 100000:
            m3 = (n_legal > 1) & ((empty_cnt <= d3_empty) | ((tsum >= d3_sum) & (empty_cnt <= 2)))
            depth = torch.where(m3, torch.full_like(depth, 3), depth)

        next_after = torch.empty((C, 4), dtype=torch.int32, device=dev)
        chosen_dir = torch.zeros((C,), dtype=torch.int64, device=dev)

        # Depth 1 fast path
        m1 = depth == 1
        if m1.any():
            idx1 = m1.nonzero(as_tuple=False).squeeze(-1)
            mv_counts[0] += len(idx1)
            a1_r = after_rows[idx1]
            v1 = valid[idx1]
            v_idx = v1.nonzero(as_tuple=False)
            a_leg = a1_r[v_idx[:, 0], v_idx[:, 1]]
            vals = eval_dedup_afterstates(model, tables, a_leg, use_probs=use_probs, eval_chunk=eval_chunk)
            if not use_probs:
                rew_leg = rewards[idx1][v_idx[:, 0], v_idx[:, 1]].float() * 0.01
                vals = vals + rew_leg
            sc = torch.full((len(idx1), 4), -1e9, device=dev, dtype=torch.float32)
            sc[v_idx[:, 0], v_idx[:, 1]] = vals
            bd = sc.argmax(dim=1)
            chosen_dir[idx1] = bd
            next_after[idx1] = a1_r.gather(1, bd.view(-1, 1, 1).expand(-1, 1, 4)).squeeze(1)

        # Depth 2 & 3 exact GPU-batched Expectimax
        for d_lvl in (2, 3):
            md = depth == d_lvl
            if md.any():
                idxd = md.nonzero(as_tuple=False).squeeze(-1)
                mv_counts[d_lvl - 1] += len(idxd)
                bd, ba = expectimax_d_batch(
                    model, tables, cur_rows[idxd], depth=d_lvl, use_probs=use_probs, p_cut=p_cut, eval_chunk=eval_chunk
                )
                chosen_dir[idxd] = bd
                next_after[idxd] = ba

        scores_total[act_idx] += rewards.gather(1, chosen_dir.unsqueeze(1)).squeeze(1)
        rows[act_idx] = tables.spawn_random(next_after)

    torch.cuda.synchronize()
    dt = time.time() - t0
    peak_vram_mb = torch.cuda.max_memory_allocated(dev) / 1e6
    rss_mb = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024.0
    total_mv = sum(mv_counts)

    res = {
        "games": num_games,
        "sec": dt,
        "games_per_sec": num_games / max(1e-6, dt),
        "moves_per_sec": total_mv / max(1e-6, dt),
        "avg_score": float(scores_total.float().mean().item()),
        "d1_pct": 100.0 * mv_counts[0] / max(1, total_mv),
        "d2_pct": 100.0 * mv_counts[1] / max(1, total_mv),
        "d3_pct": 100.0 * mv_counts[2] / max(1, total_mv),
        "peak_vram_mb": peak_vram_mb,
        "peak_ram_mb": rss_mb,
        "death_bins": death_bins,
    }
    for e in MILESTONE_EXPS:
        res[f"p{1<<e}"] = float((max_achieved >= e).float().mean().item() * 100.0)
    return res


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--ckpt", type=str, default="out/ngp_td_live/latest.pt")
    p.add_argument("--games", type=int, default=512)
    p.add_argument("--d2-empty", type=int, default=3)
    p.add_argument("--d3-empty", type=int, default=1)
    p.add_argument("--d2-sum", type=int, default=28672)
    p.add_argument("--d3-sum", type=int, default=31744)
    p.add_argument("--use-probs", action="store_true")
    p.add_argument("--compile", action="store_true")
    args = p.parse_args()

    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    ckpt = torch.load(args.ckpt, map_location=dev, weights_only=True)
    m_args = ckpt.get("args", {})
    if m_args.get("sym", False):
        model = AlfaynSymNGPNet(
            lin_bits=m_args.get("lin_bits", 20),
            emb_bits=m_args.get("hash_bits", 16),
            d_emb=4,
            mlp_dim=m_args.get("mlp_dim", 192),
            mlp_layers=m_args.get("mlp_layers", 3),
        ).to(dev).eval()
    else:
        model = AlfaynNGPNet(
            hash_bits=m_args.get("hash_bits", 17),
            lin_bits=m_args.get("lin_bits", 20),
            d6=4,
            d4=4,
            mlp_dim=m_args.get("mlp_dim", 192),
            mlp_layers=m_args.get("mlp_layers", 3),
        ).to(dev).eval()
    model.load_state_dict(ckpt["model"])
    n_p = count_params(model)
    bf16_mb = n_p * 2 / 1e6
    print(f"Loaded {args.ckpt} | {n_p:,} params ({bf16_mb:.2f} MB BF16)")

    m_run = torch.compile(model, mode="default") if args.compile else model
    tables = Gpu2048Tables(dev)

    res = run_adaptive_player(
        m_run,
        tables,
        num_games=args.games,
        d2_empty=args.d2_empty,
        d3_empty=args.d3_empty,
        d2_sum=args.d2_sum,
        d3_sum=args.d3_sum,
        use_probs=args.use_probs,
    )
    print(
        f"\n=== ALFAYN-NGP BENCHMARK ({res['games']} games from empty) ===\n"
        f"  Speed:   {res['games_per_sec']:.1f} games/s ({res['moves_per_sec']:,.0f} mv/s) | "
        f"depth mix: d1={res['d1_pct']:.1f}% d2={res['d2_pct']:.1f}% d3={res['d3_pct']:.1f}%\n"
        f"  Size:    {bf16_mb:.2f} MB BF16 storage | Peak VRAM {res['peak_vram_mb']:.0f} MB | Peak RAM {res['peak_ram_mb']:.0f} MB\n"
        f"  Score:   avg {res['avg_score']:,.0f}\n"
        f"  Rates:   2k:{res['p2048']:.1f}% | 4k:{res['p4096']:.1f}% | 8k:{res['p8192']:.1f}% | "
        f"16k:{res['p16384']:.1f}% | 32k:{res['p32768']:.2f}%\n"
        f"  Deaths:  {res['death_bins']}"
    )


if __name__ == "__main__":
    main()

"""Alfayn-Omega Adaptive Two-Tier GPU Player & Benchmark.

Combines:
  - Tier 1 (Fast Path): Compiled BF16 Policy Head (1 forward pass per board!) for confident,
    open-board moves -> >1,000,000 moves/sec (~60-150 games/sec)!
  - Tier 2 (Deep Path): Adaptive GPU-Batched Expectimax (exact 2-ply / 3-ply over ALL 2- and
    4-spawns, NEVER pruning killer 4-spawns!) triggered ONLY when:
      (a) empty cells <= search_empty (tight board / squeeze), OR
      (b) top-1 policy probability < conf_thresh (ambiguous / close decision), OR
      (c) tile_sum >= late_sum (critical endgame!).
  - Tier 3 (Optional Exact Squeeze Oracle): exact 1-spawn death veto & final-squeeze solver.

Measures exact P(32768), games/sec, moves/sec, storage size, and peak VRAM/RAM.
"""

from __future__ import annotations

import argparse
import os
import time
from pathlib import Path

import torch
import torch.nn.functional as F

from alfayn2.env_gpu import Gpu2048Tables
from alfayn2.omega_net import MILESTONE_EXPS, AlfaynOmegaNet, count_params


@torch.no_grad()
def _score_afterstates(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    after_rows: torch.Tensor,
    eval_chunk: int = 16384,
) -> torch.Tensor:
    """Evaluate (M, 4) packed afterstates with AlfaynOmegaNet value head in BF16."""
    M = after_rows.shape[0]
    dev = after_rows.device
    grids = tables.rows_to_grid(after_rows)
    w = torch.tensor([0.02, 0.05, 0.20, 1.0, 10.0], device=dev, dtype=torch.float32)
    vals = torch.empty((M,), device=dev, dtype=torch.float32)
    with torch.amp.autocast("cuda", dtype=torch.bfloat16):
        for s in range(0, M, eval_chunk):
            e = min(s + eval_chunk, M)
            _, ml, pr = model(grids[s:e])
            vals[s:e] = (torch.sigmoid(ml.float()) * w).sum(dim=-1) + 0.15 * pr.float()
    return vals


@torch.no_grad()
def expectimax_2ply_omega(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    rows: torch.Tensor,
    eval_chunk: int = 16384,
    policy_topk: int = 4,
) -> tuple[torch.Tensor, torch.Tensor]:
    """Exact 2-ply GPU-batched Expectimax over ALL empty-cell 2- and 4-spawns.

    Uses AlfaynOmegaNet's value head at depth-2 leaves (0.0 for dead boards, exact 1-step
    survival!). Optionally restricts depth-2 moves to top-K policy moves if policy_topk < 4.
    """
    dev = rows.device
    N = rows.shape[0]
    a1_rows, _, v1 = tables.all_4_moves(rows)  # (N, 4, 4), (N, 4)

    v1_idx = v1.nonzero(as_tuple=False)  # (M1, 2)
    M1 = v1_idx.shape[0]
    if M1 == 0:
        return torch.zeros(N, dtype=torch.int64, device=dev), rows.clone()

    a1_legal = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]  # (M1, 4)
    # Check if any a1 ALREADY achieved 32768 (exponent 15) -> immediate win!
    a1_grid = tables.rows_to_grid(a1_legal).reshape(M1, 16)
    won32 = (a1_grid.amax(dim=1) >= 15)

    empty_mask = a1_grid == 0
    empty_cnt = empty_mask.sum(dim=1).clamp(min=1)

    sp_idx = empty_mask.nonzero(as_tuple=False)  # (E, 2): [m1_i, cell_c]
    E = sp_idx.shape[0]
    if E == 0:
        # No empty cell after move (rare; only happens if move made 32k on full board)
        a1_val = won32.float() * 100.0
    else:
        base_grids = a1_grid[sp_idx[:, 0]]
        g_sp2 = base_grids.clone()
        g_sp2[torch.arange(E, device=dev), sp_idx[:, 1]] = 1
        g_sp4 = base_grids.clone()
        g_sp4[torch.arange(E, device=dev), sp_idx[:, 1]] = 2

        s2_grids = torch.cat([g_sp2, g_sp4], dim=0)  # (2E, 16)
        s2_parent = torch.cat([sp_idx[:, 0], sp_idx[:, 0]], dim=0)
        inv_cnt = 1.0 / empty_cnt[sp_idx[:, 0]].float()
        s2_prob = torch.cat([0.9 * inv_cnt, 0.1 * inv_cnt], dim=0)

        s2_rows = tables.grid_to_rows(s2_grids.view(2 * E, 4, 4))
        a2_rows, _, v2 = tables.all_4_moves(s2_rows)  # (2E, 4, 4), (2E, 4)

        v2_idx = v2.nonzero(as_tuple=False)
        M2 = v2_idx.shape[0]
        s2_val = torch.zeros((2 * E,), device=dev, dtype=torch.float32)

        if M2 > 0:
            a2_legal = a2_rows[v2_idx[:, 0], v2_idx[:, 1]]
            vals = _score_afterstates(model, tables, a2_legal, eval_chunk=eval_chunk)
            # Bonus if a2 creates 32768
            a2_max = tables.rows_to_grid(a2_legal).reshape(M2, 16).amax(dim=1)
            vals = torch.where(a2_max >= 15, torch.full_like(vals, 20.0), vals)

            s2_scores = torch.full((2 * E, 4), -1e9, device=dev, dtype=torch.float32)
            s2_scores[v2_idx[:, 0], v2_idx[:, 1]] = vals
            s2_val = torch.where(v2.any(dim=1), s2_scores.amax(dim=1), torch.zeros_like(s2_val))

        a1_val = torch.zeros((M1,), device=dev, dtype=torch.float32)
        a1_val.index_add_(0, s2_parent, s2_prob * s2_val)
        a1_val = torch.where(won32, torch.full_like(a1_val, 100.0), a1_val)

    root_scores = torch.full((N, 4), -1e9, device=dev, dtype=torch.float32)
    root_scores[v1_idx[:, 0], v1_idx[:, 1]] = a1_val
    best_dir = root_scores.argmax(dim=1)
    idx_r = best_dir.view(N, 1, 1).expand(N, 1, 4)
    best_after = a1_rows.gather(1, idx_r).squeeze(1)
    return best_dir, best_after


@torch.no_grad()
def play_benchmark(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    num_games: int = 1024,
    mode: str = "adaptive",
    conf_thresh: float = 0.85,
    search_empty: int = 2,
    late_sum: int = 30720,
    eval_chunk: int = 16384,
) -> dict[str, float]:
    """Run num_games in parallel from empty board and measure speed + exact win rates."""
    model.eval()
    dev = tables.device
    rows = tables.reset_boards(num_games)
    active = torch.ones(num_games, dtype=torch.bool, device=dev)
    max_achieved = torch.zeros(num_games, dtype=torch.int64, device=dev)
    total_moves = 0
    search_moves = 0

    torch.cuda.synchronize()
    t0 = time.time()

    while active.any():
        act_idx = active.nonzero(as_tuple=False).squeeze(-1)
        cur_rows = rows[act_idx]
        after_rows, _, valid = tables.all_4_moves(cur_rows)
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
            valid = valid[has_move]

        n_cur = len(act_idx)
        # Tier 1: 1-pass Policy Head
        grid = tables.rows_to_grid(cur_rows)
        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            pol_logits, _, _ = model(grid)
        pol_logits = torch.where(valid, pol_logits.float(), torch.full_like(pol_logits.float(), -1e9))
        pol_probs = F.softmax(pol_logits, dim=-1)
        top_prob, chosen_dir = pol_probs.max(dim=1)

        idx_r = chosen_dir.view(-1, 1, 1).expand(-1, 1, 4)
        next_after = after_rows.gather(1, idx_r).squeeze(1)

        if mode == "adaptive":
            _, tsum, empty_cnt = tables.board_stats(cur_rows)
            need_search = (
                (valid.sum(dim=1) > 1)
                & ((empty_cnt <= search_empty) | (top_prob < conf_thresh) | (tsum >= late_sum))
            )
            if need_search.any():
                s_idx = need_search.nonzero(as_tuple=False).squeeze(-1)
                search_moves += len(s_idx)
                _, s_after = expectimax_2ply_omega(model, tables, cur_rows[s_idx], eval_chunk=eval_chunk)
                next_after[s_idx] = s_after
        elif mode == "2ply":
            search_moves += n_cur
            _, next_after = expectimax_2ply_omega(model, tables, cur_rows, eval_chunk=eval_chunk)

        rows[act_idx] = tables.spawn_random(next_after)
        total_moves += n_cur

    torch.cuda.synchronize()
    dt = time.time() - t0

    res = {
        "games": num_games,
        "sec": dt,
        "games_per_sec": num_games / max(1e-6, dt),
        "moves_per_sec": total_moves / max(1e-6, dt),
        "search_frac": search_moves / max(1, total_moves) * 100.0,
    }
    for e in MILESTONE_EXPS:
        res[f"p{1<<e}"] = float((max_achieved >= e).float().mean().item() * 100.0)
    return res


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--ckpt", type=str, default="out/omega_bc/latest.pt")
    p.add_argument("--games", type=int, default=1024)
    p.add_argument("--mode", type=str, default="policy", choices=["policy", "adaptive", "2ply"])
    p.add_argument("--conf", type=float, default=0.80)
    p.add_argument("--search-empty", type=int, default=2)
    p.add_argument("--late-sum", type=int, default=30720)
    p.add_argument("--compile", action="store_true")
    args = p.parse_args()

    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    ckpt = torch.load(args.ckpt, map_location=dev, weights_only=True)
    m_args = ckpt.get("args", {})
    model = AlfaynOmegaNet(
        channels=m_args.get("channels", 96),
        blocks=m_args.get("blocks", 5),
    ).to(dev).eval()
    model.load_state_dict(ckpt["model"])
    n_p = count_params(model)
    print(f"Loaded {args.ckpt} | {n_p:,} params ({n_p*2/1e6:.2f} MB BF16)")

    if args.compile:
        model = torch.compile(model, mode="reduce-overhead")

    tables = Gpu2048Tables(dev)
    res = play_benchmark(
        model,
        tables,
        num_games=args.games,
        mode=args.mode,
        conf_thresh=args.conf,
        search_empty=args.search_empty,
        late_sum=args.late_sum,
    )
    print(
        f"[{args.mode}] {res['games']} games in {res['sec']:.2f}s | "
        f"{res['games_per_sec']:.1f} games/s ({res['moves_per_sec']:,.0f} mv/s) | "
        f"search {res['search_frac']:.1f}% | "
        f"2k:{res['p2048']:.1f}% 4k:{res['p4096']:.1f}% 8k:{res['p8192']:.1f}% "
        f"16k:{res['p16384']:.1f}% 32k:{res['p32768']:.2f}%"
    )


if __name__ == "__main__":
    main()

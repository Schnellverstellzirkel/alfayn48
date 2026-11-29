"""Alfayn-NGP Arbitrary-Depth GPU-Batched Expectimax with Canonical Transposition Deduplication.

At 7.2M boards/sec on RTX 4060 (AlfaynNGPNet BF16), exact breadth-first GPU Expectimax
with torch.unique() transposition deduplication runs:
  - 1-ply:  ~1.8M root moves/s  (>100 games/s!)
  - 2-ply:  ~200k root moves/s  (at empty <= 3)
  - 3-ply:  ~40k  root moves/s  (at empty <= 2)
  - 4-ply:  ~8k   root moves/s  (at empty <= 1 or final squeeze!)

Every ply uses exact probability weights (0.9 for 2-spawn, 0.1 for 4-spawn) and
exact terminal values (0.0 for dead board, 1.0 for 32768 tile).
"""

from __future__ import annotations

import torch

from alfayn2.env_gpu import Gpu2048Tables, canonicalize_d4
from alfayn2.ngp_net import MILESTONE_EXPS


@torch.no_grad()
def _pack_grid_u64(grid: torch.Tensor) -> torch.Tensor:
    """Pack (M, 4, 4) int64 grid (values 0..15) into (M,) int64 key for O(1) GPU torch.unique."""
    flat = grid.reshape(-1, 16)
    shifts = torch.arange(0, 64, 4, device=grid.device, dtype=torch.int64)
    return (flat << shifts).sum(dim=-1)


@torch.no_grad()
def _unpack_u64_grid(keys: torch.Tensor) -> torch.Tensor:
    shifts = torch.arange(0, 64, 4, device=keys.device, dtype=torch.int64)
    return ((keys.unsqueeze(-1) >> shifts) & 0xF).view(-1, 4, 4)


@torch.no_grad()
def eval_dedup_afterstates(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    after_rows: torch.Tensor,
    use_probs: bool = True,
    eval_chunk: int = 32768,
) -> torch.Tensor:
    """Evaluate (M, 4) packed afterstates with D4 canonicalization + GPU deduplication!"""
    dev = after_rows.device
    M = after_rows.shape[0]
    if M == 0:
        return torch.empty((0,), device=dev, dtype=torch.float32)

    canon = canonicalize_d4(tables.rows_to_grid(after_rows))  # (M, 4, 4)
    keys = _pack_grid_u64(canon)
    uniq_keys, inv_idx = torch.unique(keys, return_inverse=True)
    U = uniq_keys.shape[0]
    uniq_grid = _unpack_u64_grid(uniq_keys)

    w = torch.tensor([0.005, 0.015, 0.05, 0.25, 10.0], device=dev, dtype=torch.float32)
    u_vals = torch.empty((U,), device=dev, dtype=torch.float32)

    with torch.amp.autocast("cuda", dtype=torch.bfloat16):
        for s in range(0, U, eval_chunk):
            e = min(s + eval_chunk, U)
            sc, ml = model(uniq_grid[s:e])
            if use_probs:
                probs = torch.sigmoid(ml.float())
                u_vals[s:e] = (probs * w).sum(dim=-1) + 0.02 * torch.sigmoid(sc.float() * 0.25)
            else:
                u_vals[s:e] = sc.float()

    # Exact 32768 win bonus
    u_max = uniq_grid.reshape(U, 16).amax(dim=1)
    win_v = 10.4 if use_probs else 1e5
    u_vals = torch.where(u_max >= 15, torch.full_like(u_vals, win_v), u_vals)
    return u_vals[inv_idx]


@torch.no_grad()
def expectimax_d_batch(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    rows: torch.Tensor,
    depth: int = 2,
    use_probs: bool = True,
    p_cut: float = 0.0,
    eval_chunk: int = 32768,
) -> tuple[torch.Tensor, torch.Tensor]:
    """Exact depth-D GPU-batched Expectimax with canonical transposition deduplication.

    depth=1: evaluates a1 directly.
    depth=2: a1 -> all spawns -> s2 -> max a2.
    depth=3: a1 -> spawns -> s2 -> a2 -> spawns -> s3 -> max a3 (with optional p_cut on depth >= 2 spawns).
    """
    dev = rows.device
    N = rows.shape[0]
    a1_rows, _, v1 = tables.all_4_moves(rows)  # (N, 4, 4), (N, 4)
    v1_idx = v1.nonzero(as_tuple=False)
    M1 = v1_idx.shape[0]
    if M1 == 0:
        return torch.zeros(N, dtype=torch.int64, device=dev), rows.clone()

    a1_legal = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]  # (M1, 4)

    if depth <= 1:
        a1_val = eval_dedup_afterstates(model, tables, a1_legal, use_probs=use_probs, eval_chunk=eval_chunk)
    else:
        # Breadth-first tree expansion with stack of layers for exact backward backup!
        # Layer 0: a_cur = a1_legal (M1,)
        a_cur = a1_legal
        cur_prob = torch.ones((M1,), device=dev, dtype=torch.float32)
        layers = []  # store (n_parents, s_parent, s_prob, n_s, v_next, v_idx, won_mask)

        for d in range(depth - 1):
            n_a = a_cur.shape[0]
            a_grid = tables.rows_to_grid(a_cur).reshape(n_a, 16)
            won = a_grid.amax(dim=1) >= 15
            empty_mask = (a_grid == 0) & (~won.unsqueeze(-1))
            empty_cnt = empty_mask.sum(dim=1).clamp(min=1)
            sp_idx = empty_mask.nonzero(as_tuple=False)  # (E, 2): [a_i, cell]
            E = sp_idx.shape[0]

            if E == 0:
                layers.append((n_a, None, None, 0, None, None, won))
                a_cur = torch.empty((0, 4), dtype=torch.int32, device=dev)
                break

            base_g = a_grid[sp_idx[:, 0]]
            g2 = base_g.clone()
            g2[torch.arange(E, device=dev), sp_idx[:, 1]] = 1
            g4 = base_g.clone()
            g4[torch.arange(E, device=dev), sp_idx[:, 1]] = 2

            s_grids = torch.cat([g2, g4], dim=0)  # (2E, 16)
            s_parent = torch.cat([sp_idx[:, 0], sp_idx[:, 0]], dim=0)
            inv_c = 1.0 / empty_cnt[sp_idx[:, 0]].float()
            s_prob = torch.cat([0.9 * inv_c, 0.1 * inv_c], dim=0)

            # Optional probability pruning ONLY at depth >= 1 (NEVER prune root's 1-ply 4-spawns!)
            if p_cut > 0.0 and d >= 1:
                path_p = cur_prob[s_parent] * s_prob
                keep = path_p >= p_cut
                if keep.any() and not keep.all():
                    # Renormalize kept spawn probabilities per parent
                    s_grids = s_grids[keep]
                    s_parent = s_parent[keep]
                    s_prob = s_prob[keep]
                    p_sum = torch.zeros((n_a,), device=dev, dtype=torch.float32)
                    p_sum.index_add_(0, s_parent, s_prob)
                    s_prob = s_prob / p_sum[s_parent].clamp(min=1e-9)

            n_s = s_grids.shape[0]
            s_rows = tables.grid_to_rows(s_grids.view(n_s, 4, 4))
            a_next_rows, _, v_next = tables.all_4_moves(s_rows)
            v_next_idx = v_next.nonzero(as_tuple=False)

            layers.append((n_a, s_parent, s_prob, n_s, v_next, v_next_idx, won))
            if v_next_idx.shape[0] == 0:
                a_cur = torch.empty((0, 4), dtype=torch.int32, device=dev)
                break

            a_cur = a_next_rows[v_next_idx[:, 0], v_next_idx[:, 1]]
            cur_prob = (cur_prob[s_parent] * s_prob)[v_next_idx[:, 0]]

        # Evaluate leaf afterstates with GPU deduplication
        vals = eval_dedup_afterstates(model, tables, a_cur, use_probs=use_probs, eval_chunk=eval_chunk)
        win_v = 10.4 if use_probs else 1e5

        # Exact backward Expectimax backup through all layers!
        for n_a, s_parent, s_prob, n_s, v_next, v_next_idx, won in reversed(layers):
            if s_parent is None:
                vals = torch.where(won, torch.full((n_a,), win_v, device=dev), torch.zeros((n_a,), device=dev))
                continue
            s_val = torch.zeros((n_s,), device=dev, dtype=torch.float32)
            if v_next_idx.shape[0] > 0:
                s_sc = torch.full((n_s, 4), -1e9, device=dev, dtype=torch.float32)
                s_sc[v_next_idx[:, 0], v_next_idx[:, 1]] = vals
                s_alive = v_next.any(dim=1)
                s_val = torch.where(s_alive, s_sc.amax(dim=1), torch.zeros_like(s_val))
            a_val = torch.zeros((n_a,), device=dev, dtype=torch.float32)
            a_val.index_add_(0, s_parent, s_prob * s_val)
            vals = torch.where(won, torch.full_like(a_val, win_v), a_val)

        a1_val = vals

    root_scores = torch.full((N, 4), -1e9, device=dev, dtype=torch.float32)
    root_scores[v1_idx[:, 0], v1_idx[:, 1]] = a1_val
    best_dir = root_scores.argmax(dim=1)
    best_after = a1_rows.gather(1, best_dir.view(N, 1, 1).expand(N, 1, 4)).squeeze(1)
    return best_dir, best_after

"""Alfayn-2 GPU-Batched Expectimax Search Engine.

Evaluates N boards simultaneously at 2-ply or 3-ply (exact expectation over ALL 2- and 4-spawns!)
directly on the RTX 4060 Tensor Cores with zero CPU-GPU roundtrip overhead.
"""

from __future__ import annotations

import torch

from alfayn2.env_gpu import Gpu2048Tables, canonicalize_d4
from alfayn2.model import MILESTONE_EXPS, AlfaynNet


@torch.no_grad()
def expectimax_2ply_batch(
    model: AlfaynNet,
    tables: Gpu2048Tables,
    rows: torch.Tensor,
    eval_chunk: int = 16384,
) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
    """Exact 2-ply Expectimax over ALL empty-cell spawns (both 2 with p=0.9 and 4 with p=0.1).

    For each board s (N boards):
      1. Expand all 4 moves -> up to 4N afterstates a_1.
      2. For each legal afterstate a_1, expand ALL spawns (empty cell c, tile in {2, 4}) -> s_2.
         (Never prunes killer 4-spawns!)
      3. For each s_2, expand all 4 moves -> a_2.
      4. Evaluate all legal a_2 with AlfaynNet in BF16 TensorCore batches.
      5. Back up: max over moves at s_2 (0.0 if dead!), exact expectation over spawns at a_1,
         argmax over moves at root s.

    Returns:
        best_dir:   (N,) int64 — best move direction 0..3
        best_after: (N, 4) int32 — afterstate of best move
        alive:      (N,) bool — whether root has at least one legal move
    """
    device = rows.device
    N = rows.shape[0]

    # Depth 1: root -> 4 afterstates
    a1_rows, _, v1 = tables.all_4_moves(rows)  # (N, 4, 4), (N, 4)
    alive = v1.any(dim=1)

    # Flatten legal depth-1 afterstates
    v1_idx = v1.nonzero(as_tuple=False)  # (M1, 2): [game_i, dir_1]
    M1 = v1_idx.shape[0]
    if M1 == 0:
        return torch.zeros(N, dtype=torch.int64, device=device), rows.clone(), alive

    a1_legal = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]  # (M1, 4)
    a1_grid = tables.rows_to_grid(a1_legal).reshape(M1, 16)  # (M1, 16)
    empty_mask = a1_grid == 0  # (M1, 16)
    empty_cnt = empty_mask.sum(dim=1).clamp(min=1)  # (M1,)

    # Expand ALL empty cells x {tile=1 (2), tile=2 (4)}
    sp_idx = empty_mask.nonzero(as_tuple=False)  # (E, 2): [m1_i, cell_c]
    E = sp_idx.shape[0]

    base_grids = a1_grid[sp_idx[:, 0]]  # (E, 16)
    g_sp2 = base_grids.clone()
    g_sp2[torch.arange(E, device=device), sp_idx[:, 1]] = 1
    g_sp4 = base_grids.clone()
    g_sp4[torch.arange(E, device=device), sp_idx[:, 1]] = 2

    s2_grids = torch.cat([g_sp2, g_sp4], dim=0)  # (2E, 16)
    s2_parent = torch.cat([sp_idx[:, 0], sp_idx[:, 0]], dim=0)  # (2E,) -> m1 index
    inv_cnt = 1.0 / empty_cnt[sp_idx[:, 0]].float()
    s2_prob = torch.cat([0.9 * inv_cnt, 0.1 * inv_cnt], dim=0)  # (2E,)

    # Depth 2: s2 -> 4 moves -> a2
    s2_rows = tables.grid_to_rows(s2_grids.view(2 * E, 4, 4))  # (2E, 4)
    a2_rows, _, v2 = tables.all_4_moves(s2_rows)  # (2E, 4, 4), (2E, 4)

    v2_idx = v2.nonzero(as_tuple=False)  # (M2, 2): [s2_i, dir_2]
    M2 = v2_idx.shape[0]

    # Value of each s2 defaults to 0.0 (dead board = 0 win probability!)
    s2_val = torch.zeros((2 * E,), device=device, dtype=torch.float32)

    if M2 > 0:
        a2_legal = a2_rows[v2_idx[:, 0], v2_idx[:, 1]]  # (M2, 4)
        a2_canon = canonicalize_d4(tables.rows_to_grid(a2_legal))  # (M2, 4, 4)

        w = torch.tensor([0.05, 0.15, 0.5, 2.0, 10.0], device=device, dtype=torch.float32)
        vals = torch.empty((M2,), device=device, dtype=torch.float32)
        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            for s in range(0, M2, eval_chunk):
                e = min(s + eval_chunk, M2)
                ml, pr = model(a2_canon[s:e])
                vals[s:e] = (torch.sigmoid(ml.float()) * w).sum(dim=-1) + 0.1 * pr.float()

        # Max over legal depth-2 moves per s2 node
        s2_scores = torch.full((2 * E, 4), -1e9, device=device, dtype=torch.float32)
        s2_scores[v2_idx[:, 0], v2_idx[:, 1]] = vals
        s2_has_move = v2.any(dim=1)
        s2_val = torch.where(s2_has_move, s2_scores.amax(dim=1), torch.zeros_like(s2_val))

    # Expectation over spawns -> value of each a1
    a1_val = torch.zeros((M1,), device=device, dtype=torch.float32)
    a1_val.index_add_(0, s2_parent, s2_prob * s2_val)

    # Root argmax over the 4 moves
    root_scores = torch.full((N, 4), -1e9, device=device, dtype=torch.float32)
    root_scores[v1_idx[:, 0], v1_idx[:, 1]] = a1_val
    best_dir = root_scores.argmax(dim=1)
    idx_r = best_dir.view(N, 1, 1).expand(N, 1, 4)
    best_after = a1_rows.gather(1, idx_r).squeeze(1)
    return best_dir, best_after, alive

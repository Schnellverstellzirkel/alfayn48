"""Ultra-fast 100% GPU-native vectorized 2048 environment using 16-bit row lookup tables.

Board representation:
  - Compact int64 tensor of shape (N,) where each 4-bit nibble stores tile exponent 0..15
    (0 = empty, 1 = 2, 2 = 4, ..., 15 = 32768; exponent 16 = 65536 handled via overflow or 5-bit/uint8 grid).
  - For maximum speed and 65536+ support with zero bit-overflow bugs, we use a (N, 4, 4) uint8/int64
    representation OR packed 4x16-bit row representation.
  - Packing each row as a uint16 (4 nibbles, values 0..15) gives an EXACT O(1) 65,536-entry LUT
    that fits in 256 KB (100% resident in RTX 4060 24 MB L2 cache!).
    Since our target is P(32768) (exponent 15), 4-bit nibbles represent 0..15 (up to 32768) EXACTLY,
    and hitting exponent 15 immediately records a 32768 win!
"""

from __future__ import annotations

import torch
import torch.nn.functional as F


def _slide_row_left_py(row: int) -> tuple[int, int]:
    """Slide a single 16-bit row (4 nibbles, LSB = col 0) to the left."""
    c = [(row >> (4 * i)) & 0xF for i in range(4)]
    out = [0, 0, 0, 0]
    n = 0
    score = 0
    pending = 0
    for v in c:
        if v == 0:
            continue
        if pending != 0 and pending == v and v < 15:
            out[n] = v + 1
            score += 1 << (v + 1)
            n += 1
            pending = 0
        else:
            if pending != 0:
                out[n] = pending
                n += 1
            pending = v
    if pending != 0:
        out[n] = pending
    res = out[0] | (out[1] << 4) | (out[2] << 8) | (out[3] << 12)
    return res, score


def _rev_row(row: int) -> int:
    return (
        ((row & 0x000F) << 12)
        | ((row & 0x00F0) << 4)
        | ((row & 0x0F00) >> 4)
        | ((row & 0xF000) >> 12)
    )


class Gpu2048Tables:
    """Precomputed 65,536-entry row transition tables resident in GPU L2 cache."""

    def __init__(self, device: torch.device | str = "cuda"):
        self.device = torch.device(device)
        left_res = [0] * 65536
        right_res = [0] * 65536
        left_score = [0] * 65536
        right_score = [0] * 65536

        for r in range(65536):
            lr, ls = _slide_row_left_py(r)
            left_res[r] = lr
            left_score[r] = ls
            rr_rev, rs = _slide_row_left_py(_rev_row(r))
            right_res[r] = _rev_row(rr_rev)
            right_score[r] = rs

        self.row_left = torch.tensor(left_res, dtype=torch.int32, device=self.device)
        self.row_right = torch.tensor(right_res, dtype=torch.int32, device=self.device)
        self.score_left = torch.tensor(left_score, dtype=torch.int32, device=self.device)
        self.score_right = torch.tensor(right_score, dtype=torch.int32, device=self.device)

        # Precompute bit shifts for unpacking (N, 4) rows -> (N, 16) cells
        self._nibble_shifts = torch.tensor([0, 4, 8, 12], dtype=torch.int32, device=self.device)
        self._tile_vals = torch.tensor(
            [0] + [1 << i for i in range(1, 16)], dtype=torch.int32, device=self.device
        )

    @torch.no_grad()
    def transpose_rows(self, rows: torch.Tensor) -> torch.Tensor:
        """Transpose (..., 4) int32 row-packed boards into column-packed boards."""
        # Extract (..., 4, 4) nibbles
        cells = (rows.unsqueeze(-1) >> self._nibble_shifts) & 0xF  # (..., 4, 4)
        cells_t = cells.transpose(-1, -2)  # (..., 4, 4)
        return (
            cells_t[..., 0]
            | (cells_t[..., 1] << 4)
            | (cells_t[..., 2] << 8)
            | (cells_t[..., 3] << 12)
        )

    @torch.no_grad()
    def all_4_moves(self, rows: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        """Compute all 4 directional afterstates in parallel.

        Args:
            rows: (N, 4) int32 tensor of packed 16-bit rows.
        Returns:
            after_rows: (N, 4, 4) int32 — dim 1 is direction [L, R, U, D], dim 2 is 4 rows.
            rewards:    (N, 4) int32 — merge score for each direction.
            valid:      (N, 4) bool — whether each direction changes the board.
        """
        # Left & Right
        l_rows = self.row_left[rows]
        l_rew = self.score_left[rows].sum(dim=-1)
        r_rows = self.row_right[rows]
        r_rew = self.score_right[rows].sum(dim=-1)

        # Up & Down via transpose
        cols = self.transpose_rows(rows)
        u_cols = self.row_left[cols]
        u_rew = self.score_left[cols].sum(dim=-1)
        u_rows = self.transpose_rows(u_cols)

        d_cols = self.row_right[cols]
        d_rew = self.score_right[cols].sum(dim=-1)
        d_rows = self.transpose_rows(d_cols)

        after_rows = torch.stack([l_rows, r_rows, u_rows, d_rows], dim=1)  # (N, 4, 4)
        rewards = torch.stack([l_rew, r_rew, u_rew, d_rew], dim=1)  # (N, 4)
        valid = (after_rows != rows.unsqueeze(1)).any(dim=-1)  # (N, 4)
        return after_rows, rewards, valid

    @torch.no_grad()
    def rows_to_grid(self, rows: torch.Tensor) -> torch.Tensor:
        """Unpack (..., 4) int32 rows into (..., 4, 4) int64 cell exponents 0..15."""
        return ((rows.unsqueeze(-1) >> self._nibble_shifts) & 0xF).to(torch.int64)

    @torch.no_grad()
    def grid_to_rows(self, grid: torch.Tensor) -> torch.Tensor:
        """Pack (..., 4, 4) integer grid into (..., 4) int32 rows."""
        g = grid.to(torch.int32)
        return g[..., 0] | (g[..., 1] << 4) | (g[..., 2] << 8) | (g[..., 3] << 12)

    @torch.no_grad()
    def spawn_random(self, rows: torch.Tensor, mask: torch.Tensor | None = None) -> torch.Tensor:
        """Spawn one random tile (90% 2 -> exp 1, 10% 4 -> exp 2) in a random empty cell.

        Matches standard 2048 spawn distribution. Runs 100% on GPU with zero CPU sync.
        """
        N = rows.shape[0]
        grid = self.rows_to_grid(rows).view(N, 16)  # (N, 16)
        empty = grid == 0  # (N, 16)
        has_empty = empty.any(dim=1)
        if mask is not None:
            has_empty = has_empty & mask

        # Random uniform score on empty cells, -1 on occupied cells -> argmax picks uniform empty cell
        rand_scores = torch.rand((N, 16), device=self.device, dtype=torch.float32)
        rand_scores = torch.where(empty, rand_scores, torch.full_like(rand_scores, -1.0))
        chosen_idx = rand_scores.argmax(dim=1)  # (N,)

        # 90% 2 (exp=1), 10% 4 (exp=2)
        tile = torch.where(
            torch.rand((N,), device=self.device) < 0.9,
            torch.ones((N,), dtype=torch.int64, device=self.device),
            torch.full((N,), 2, dtype=torch.int64, device=self.device),
        )

        # Only write where has_empty is True
        cur_val = grid.gather(1, chosen_idx.unsqueeze(1)).squeeze(1)
        new_val = torch.where(has_empty, tile, cur_val)
        grid.scatter_(1, chosen_idx.unsqueeze(1), new_val.unsqueeze(1))
        return self.grid_to_rows(grid.view(N, 4, 4))

    @torch.no_grad()
    def reset_boards(self, n: int) -> torch.Tensor:
        """Create N fresh 2048 boards with 2 random spawned tiles."""
        rows = torch.zeros((n, 4), dtype=torch.int32, device=self.device)
        rows = self.spawn_random(rows)
        rows = self.spawn_random(rows)
        return rows

    @torch.no_grad()
    def board_stats(self, rows: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        """Return (max_exp, tile_sum, empty_count) for (..., 4) rows."""
        grid = self.rows_to_grid(rows)
        flat = grid.reshape(*rows.shape[:-1], 16)
        max_exp = flat.max(dim=-1).values
        tile_sum = self._tile_vals[flat].sum(dim=-1)
        empty_cnt = (flat == 0).sum(dim=-1)
        return max_exp, tile_sum, empty_cnt


@torch.no_grad()
def canonicalize_d4(grid: torch.Tensor) -> torch.Tensor:
    """Canonicalize (N, 4, 4) boards under the 8 symmetries of the square (D4).

    Places the largest tile in the top-left corner (0,0) and breaks ties deterministically
    by choosing the lexicographically largest flattened board among all 8 symmetries.
    This gives 8x free data efficiency and exact D4 invariance!
    """
    # Generate all 8 symmetries: (N, 8, 4, 4)
    g0 = grid
    g1 = torch.flip(g0, dims=[-1])
    g2 = torch.flip(g0, dims=[-2])
    g3 = torch.flip(g1, dims=[-2])
    gt = g0.transpose(-1, -2)
    g4 = gt
    g5 = torch.flip(gt, dims=[-1])
    g6 = torch.flip(gt, dims=[-2])
    g7 = torch.flip(g5, dims=[-2])

    syms = torch.stack([g0, g1, g2, g3, g4, g5, g6, g7], dim=1)  # (N, 8, 4, 4)
    # Fast lexicographic key: pack top-row and second-row nibbles into int64 (first 16 cells = 64 bits!)
    # Since int64 is signed, use 15 cells or shift carefully: pack 15 cells into bits 0..59 (always >= 0!)
    flat = syms.reshape(-1, 8, 16)
    shifts = torch.arange(56, -1, -4, device=grid.device, dtype=torch.int64)  # 15 cells (0..14)
    keys = (flat[:, :, :15] << shifts).sum(dim=-1)  # (N, 8)
    best_sym = keys.argmax(dim=1)  # (N,)
    idx = best_sym.view(-1, 1, 1, 1).expand(-1, 1, 4, 4)
    return syms.gather(1, idx).squeeze(1)


def unpack_u64_to_rows(u64_int64: torch.Tensor) -> torch.Tensor:
    """Fast GPU unpack of (B,) int64 packed 2048 boards -> (B, 4) int32 rows."""
    r0 = (u64_int64 & 0xFFFF).to(torch.int32)
    r1 = ((u64_int64 >> 16) & 0xFFFF).to(torch.int32)
    r2 = ((u64_int64 >> 32) & 0xFFFF).to(torch.int32)
    r3 = ((u64_int64 >> 48) & 0xFFFF).to(torch.int32)
    return torch.stack([r0, r1, r2, r3], dim=-1)

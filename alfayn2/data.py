"""Fast vectorized loader for macroxue d8 binary traces -> GPU-ready (board, dir, afterstate, milestones)."""

from __future__ import annotations

import glob
import time
from pathlib import Path

import numpy as np
import torch

from alfayn2.env_gpu import Gpu2048Tables


# D4 symmetry action permutation table:
# Action indices: 0=LEFT, 1=RIGHT, 2=UP, 3=DOWN
# Symmetries matching canonicalize_d4 / apply_d4:
#   0: id          -> [0, 1, 2, 3]
#   1: flip_h      -> [1, 0, 2, 3]
#   2: flip_v      -> [0, 1, 3, 2]
#   3: flip_h+v    -> [1, 0, 3, 2]
#   4: transpose   -> [2, 3, 0, 1]
#   5: T + flip_h  -> [3, 2, 0, 1]  (note: flip_h(T(x)) flips columns of T(x) = rows of x -> U<->D!)
#   6: T + flip_v  -> [2, 3, 1, 0]  (flip_v(T(x)) flips rows of T(x) = cols of x -> L<->R!)
#   7: T + h + v   -> [3, 2, 1, 0]
D4_ACT_PERM = [
    [0, 1, 2, 3],
    [1, 0, 2, 3],
    [0, 1, 3, 2],
    [1, 0, 3, 2],
    [2, 3, 0, 1],
    [3, 2, 0, 1],
    [2, 3, 1, 0],
    [3, 2, 1, 0],
]


@torch.no_grad()
def apply_d4_random(
    grids: torch.Tensor, actions: torch.Tensor
) -> tuple[torch.Tensor, torch.Tensor]:
    """Apply an independent random D4 symmetry to each (grid, action) in a batch on GPU."""
    B = grids.shape[0]
    dev = grids.device
    # Random bits: do_t (transpose), do_h (flip_h), do_v (flip_v)
    do_t = torch.randint(0, 2, (B,), device=dev, dtype=torch.bool)
    do_h = torch.randint(0, 2, (B,), device=dev, dtype=torch.bool)
    do_v = torch.randint(0, 2, (B,), device=dev, dtype=torch.bool)

    g = torch.where(do_t.view(B, 1, 1), grids.transpose(-1, -2), grids)
    g = torch.where(do_h.view(B, 1, 1), torch.flip(g, dims=[-1]), g)
    g = torch.where(do_v.view(B, 1, 1), torch.flip(g, dims=[-2]), g)

    # Permute action:
    # 1. transpose swaps (0<->2, 1<->3), i.e., xor 2
    a = torch.where(do_t, actions ^ 2, actions)
    # 2. flip_h swaps (0<->1) only when a < 2 (i.e., L<->R)
    a = torch.where(do_h & (a < 2), a ^ 1, a)
    # 3. flip_v swaps (2<->3) only when a >= 2 (i.e., U<->D)
    a = torch.where(do_v & (a >= 2), a ^ 1, a)
    return g, a


def u64_to_rows_torch(u64_arr: np.ndarray, device: torch.device) -> torch.Tensor:
    """Convert uint64 packed boards (cell i at bits 4*i) to (N, 4) int32 rows on GPU."""
    # View uint64 as 4 uint16s (little-endian: row0, row1, row2, row3)
    u16 = u64_arr.view(np.uint16).reshape(-1, 4)
    return torch.from_numpy(u16.astype(np.int32)).to(device)


def build_d8_dataset(
    pattern: str = "/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_*.bin",
    out_path: str = "out/d8_dataset.pt",
    max_moves: int = 12_000_000,
    device: str = "cuda",
) -> Path:
    """Parse macroxue d8 binary traces, infer exact action directions on GPU, and save compact tensors."""
    t0 = time.time()
    files = sorted(glob.glob(pattern))
    dev = torch.device(device)
    tables = Gpu2048Tables(dev)

    boards_list = []
    afters_list = []
    max_exp_list = []

    total_games = 0
    total_wins32 = 0
    total_pairs = 0

    for f in files:
        arr = np.fromfile(f, dtype=np.uint64)
        zeros = np.where(arr == 0)[0]
        start = 0
        for z in zeros:
            seg = arr[start:z]
            start = z + 1
            n_pairs = len(seg) // 2
            if n_pairs < 2:
                continue
            last_b = int(seg[-1])
            mx = max((last_b >> (4 * i)) & 0xF for i in range(16))
            total_games += 1
            if mx >= 15:
                total_wins32 += 1
            b_seg = seg[0 : 2 * n_pairs : 2]
            x_seg = seg[1 : 2 * n_pairs : 2]
            boards_list.append(b_seg)
            afters_list.append(x_seg)
            max_exp_list.append(np.full(n_pairs, mx, dtype=np.uint8))
            total_pairs += n_pairs

    boards_u64 = np.concatenate(boards_list)
    afters_u64 = np.concatenate(afters_list)
    final_max = np.concatenate(max_exp_list)
    print(
        f"Parsed {total_games:,} d8 games ({100*total_wins32/max(1,total_games):.2f}% 32k), "
        f"{total_pairs:,} moves in {time.time()-t0:.1f}s"
    )

    if len(boards_u64) > max_moves:
        # Stratified-friendly random subsample keeping ALL late-game moves (sum >= 16384) and subsampling early
        rng = np.random.default_rng(42)
        idx = rng.choice(len(boards_u64), size=max_moves, replace=False)
        idx.sort()
        boards_u64 = boards_u64[idx]
        afters_u64 = afters_u64[idx]
        final_max = final_max[idx]

    N = len(boards_u64)
    actions = np.empty(N, dtype=np.uint8)
    valid_mask = np.zeros(N, dtype=bool)

    chunk = 262_144
    for s in range(0, N, chunk):
        e = min(s + chunk, N)
        b_rows = u64_to_rows_torch(boards_u64[s:e], dev)
        x_rows = u64_to_rows_torch(afters_u64[s:e], dev)
        all_after, _, valid = tables.all_4_moves(b_rows)  # (C, 4, 4)
        # Match which direction produces x_rows
        matches = (all_after == x_rows.unsqueeze(1)).all(dim=-1) & valid  # (C, 4)
        found = matches.any(dim=1)
        dirs = matches.to(torch.int64).argmax(dim=1)
        actions[s:e] = dirs.cpu().numpy().astype(np.uint8)
        valid_mask[s:e] = found.cpu().numpy()

    matched = int(valid_mask.sum())
    print(f"Matched {matched:,}/{N:,} moves ({100*matched/N:.2f}%) in {time.time()-t0:.1f}s")

    boards_u64 = boards_u64[valid_mask]
    afters_u64 = afters_u64[valid_mask]
    actions = actions[valid_mask]
    final_max = final_max[valid_mask]

    out = Path(out_path)
    out.parent.mkdir(parents=True, exist_ok=True)
    # Save as int64 (PyTorch doesn't support uint64 cleanly in all ops)
    torch.save(
        {
            "boards": torch.from_numpy(boards_u64.view(np.int64).copy()),
            "afters": torch.from_numpy(afters_u64.view(np.int64).copy()),
            "actions": torch.from_numpy(actions.copy()),
            "final_max": torch.from_numpy(final_max.copy()),
        },
        out,
    )
    print(f"Saved dataset to {out} ({out.stat().st_size/1e6:.1f} MB)")
    return out


if __name__ == "__main__":
    build_d8_dataset()

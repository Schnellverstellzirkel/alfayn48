#!/usr/bin/env python3
"""Generate canonical K=9 (65,408: tiles 32768..128) seed arrangements for exact blkud --target 16 --dup 7 --dupadj."""
from __future__ import annotations
import argparse, struct, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from tests.e2e import oracle_2048 as o2048


def pack16(cells: list[int]) -> int:
    b = 0
    for i, e in enumerate(cells):
        b |= (e & 15) << (4 * i)
    return b


def gen_seeds(core_only: bool = False) -> list[int]:
    canon: set[int] = set()

    def add(cells: list[int]) -> None:
        b = pack16(cells)
        cb, _ = o2048.canon_board_with_k(b)
        canon.add(cb)

    # 1. DPDF 2x4 + 128 anywhere in rows 2-3 (8 positions)
    dpdf_base = [15, 14, 13, 12, 11, 10, 9, 8, 0, 0, 0, 0, 0, 0, 0, 0]
    for c7 in range(8, 16):
        b = list(dpdf_base)
        b[c7] = 7
        add(b)
    # 2. Snake 2x4 + 128 anywhere in rows 2-3 (8 positions)
    snake_base = [15, 14, 13, 12, 8, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0]
    for c7 in range(8, 16):
        b = list(snake_base)
        b[c7] = 7
        add(b)
    # 3. Globally Optimal J-Hook Cave (#1 fixed-wall 18.894% vs 9.99% DPDF!) + Canal-3x3-Snake
    for canal in [
        [15, 14, 13, 0, 10, 11, 12, 0,  9,  0,  0, 0, 8, 7, 0, 0],
        [15, 14, 13, 0, 10, 11, 12, 0,  9,  8,  7, 0, 0, 0, 0, 0],
        [15, 14, 13, 0, 10, 11, 12, 0,  7,  8,  9, 0, 0, 0, 0, 0],
    ]:
        add(canal)
    if core_only:
        return sorted(canon)

    # Extended Row-B / Canal / 2x3 Lock-4 seeds
    dpdf_7 = [15, 14, 13, 12, 11, 10, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    for c8 in [7, 8, 9, 10, 11]:
        for c7 in range(7, 16):
            if c7 == c8:
                continue
            b = list(dpdf_7)
            b[c8] = 8
            b[c7] = 7
            add(b)
    snake_7 = [15, 14, 13, 12, 0, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0]
    for c8 in [4, 8, 9, 10, 11]:
        for c7 in [4, 8, 9, 10, 11, 12, 13, 14, 15]:
            if c7 == c8:
                continue
            b = list(snake_7)
            b[c8] = 8
            b[c7] = 7
            add(b)

    # 3. Canal / Reversed-Snake / Swapped-tail variants (e.g. 9,8 swapped or 10,9,8 shifted left/right)
    for r1 in [
        [11, 10, 8, 9],
        [11, 9, 10, 8],
        [9, 8, 10, 11],
        [8, 10, 9, 11],
        [11, 10, 9, 0],
        [0, 11, 10, 9],
        [0, 9, 10, 11],
    ]:
        zeros = [i for i, v in enumerate(r1) if v == 0]
        if not zeros:
            for c7 in range(8, 16):
                b = [15, 14, 13, 12] + r1 + [0] * 8
                b[c7] = 7
                add(b)
        else:
            for c8 in range(8, 12):
                for c7 in range(8, 16):
                    if c7 == c8:
                        continue
                    b = [15, 14, 13, 12] + r1 + [0] * 8
                    b[c8] = 8
                    b[c7] = 7
                    add(b)

    # 4. 2x3 Lock-4 / L-3x3 / Canal-3x3-Snake variants (Canal-3x3-Snake achieves 15.73% vs 13.88% fixed-wall!)
    for top6 in [
        [15, 14, 11, 10, 13, 12, 9, 8],
        [15, 13, 11, 10, 14, 12, 9, 8],
        [15, 14, 12, 11, 13, 10, 9, 8],
        [15, 14, 13, 11, 12, 10, 9, 8],
    ]:
        for c7 in range(8, 16):
            b = top6 + [0] * 8
            b[c7] = 7
            add(b)
    # Exact 3x3 Snake / Canal blocks (leaving 7-cell L-corridor with 128 at inner corner (2,2)!)
    for canal in [
        [15, 14, 13, 0, 10, 11, 12, 0,  9,  8,  7, 0, 0, 0, 0, 0],
        [15, 14, 13, 0, 10, 11, 12, 0,  7,  8,  9, 0, 0, 0, 0, 0],
        [15, 14, 13, 0, 12, 11, 10, 0,  9,  8,  7, 0, 0, 0, 0, 0],
        [15, 14, 13, 0, 12, 11, 10, 0,  7,  8,  9, 0, 0, 0, 0, 0],
    ]:
        add(canal)

    return sorted(canon)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("out", type=Path, help="Output .u64 seed file")
    ap.add_argument("--core", action="store_true", help="Emit 18 balanced core seeds (DPDF + Snake + Canal-3x3-Snake)")
    args = ap.parse_args()
    seeds = gen_seeds(core_only=args.core)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with open(args.out, "wb") as f:
        for b in seeds:
            f.write(struct.pack("<Q", b))
    print(f"Wrote {len(seeds)} canonical K=9 (65,408) seed arrangements -> {args.out}")


if __name__ == "__main__":
    main()

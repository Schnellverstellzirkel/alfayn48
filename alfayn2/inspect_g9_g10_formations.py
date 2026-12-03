#!/usr/bin/env python3
"""Measure G=10 (S=31,744, 5-tile) and G=9 (S=32,256, 6-tile) formation adoption
and exact P(32,768) conversion rates from verified VRS1 replay archives."""
from __future__ import annotations

import argparse
import collections
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO))
from tests.e2e import binary_codecs as bc, oracle_2048 as o2048

D4_PERMS = [
    (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15),
    (3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12),
    (12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3),
    (15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0),
    (0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15),
    (12, 8, 4, 0, 13, 9, 5, 1, 14, 10, 6, 2, 15, 11, 7, 3),
    (3, 7, 11, 15, 2, 6, 10, 14, 1, 5, 9, 13, 0, 4, 8, 12),
    (15, 11, 7, 3, 14, 10, 6, 2, 13, 9, 5, 1, 12, 8, 4, 0),
]


def canon_ge(b: list[int], g: int) -> tuple[int, ...]:
    arr = [e if e >= g else 0 for e in b]
    return max(tuple(arr[i] for i in p) for p in D4_PERMS)


G10_NAMES = {
    canon_ge([14, 13, 12, 11, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 10): "DPDF5(1,0)",
    canon_ge([14, 13, 12, 11, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 10): "Row1-Mid1(1,1)",
    canon_ge([14, 13, 12, 11, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0], 10): "Row1-Mid2(1,2)",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0], 10): "Snake5(1,3)",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0], 10): "3x4-Row2C0",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0], 10): "3x4-Row2C1",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0], 10): "3x4-Row2C2",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0], 10): "3x4-Row2C3",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0], 10): "3x4-Row3C0",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0], 10): "3x4-Row3C1",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 0], 10): "3x4-Row3C2",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10], 10): "3x4-Row3C3",
    canon_ge([14, 13, 12, 0, 10, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 0], 10): "DPDF5-Drop11",
    canon_ge([0, 14, 10, 0, 0, 13, 0, 0, 0, 12, 0, 0, 0, 11, 0, 0], 10): "DPDF5-WallShift",
    canon_ge([14, 13, 12, 0, 0, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0], 10): "L3-Snake5",
    canon_ge([14, 13, 12, 0, 11, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 10): "L3-DPDF5",
    canon_ge([14, 13, 0, 0, 11, 12, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0], 10): "Block2x3-5",
}

G9_NAMES = {
    canon_ge([14, 13, 12, 11, 10, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 9): "DPDF6",
    canon_ge([14, 13, 12, 11, 0, 0, 9, 10, 0, 0, 0, 0, 0, 0, 0, 0], 9): "Snake6",
    canon_ge([14, 13, 12, 0, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0], 9): "L3-Snake6",
    canon_ge([14, 13, 12, 0, 11, 10, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0], 9): "L3-DPDF6",
    canon_ge([14, 13, 12, 11, 0, 0, 0, 10, 0, 0, 0, 9, 0, 0, 0, 0], 9): "LL-Snake6",
    canon_ge([14, 13, 12, 11, 10, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0], 9): "LL-DPDF6",
    canon_ge([14, 13, 0, 0, 11, 12, 0, 0, 10, 9, 0, 0, 0, 0, 0, 0], 9): "Block2x3-Fold6",
}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", type=Path)
    args = ap.parse_args()

    g10_cnt = collections.Counter()
    g10_win = collections.Counter()
    g9_cnt = collections.Counter()
    g9_win = collections.Counter()
    n = 0

    for g in bc.iter_vrs1_games(args.vrs, verify_crc=False, decode_plies=True):
        n += 1
        b = list(o2048.u64_to_board16(g.init_b0))
        won32 = g.max_tile >= 32768
        f10 = None
        f9 = None
        for p in g.plies:
            s = sum((1 << e) for e in b if e)
            me = max(b)
            if me == 14:
                if f10 is None and s >= 31744 and (10 in b):
                    f10 = G10_NAMES.get(canon_ge(b, 10), "Other-G10")
                if f9 is None and s >= 32256 and (10 in b) and (9 in b):
                    f9 = G9_NAMES.get(canon_ge(b, 9), "Other-G9")
            nb, _, _ = o2048.move(b, p.direction)
            b = list(nb)
            b[p.spawn_cell] = 2 if p.spawn_val_is4 else 1
        if f10 is not None:
            g10_cnt[f10] += 1
            if won32:
                g10_win[f10] += 1
        if f9 is not None:
            g9_cnt[f9] += 1
            if won32:
                g9_win[f9] += 1

    print(f"=== G=10 (free11, S>=31,744) & G=9 (free10, S>=32,256) Adoption: {args.vrs.name} (N={n}) ===")
    t10 = sum(g10_cnt.values())
    print(f"  G=10 (16K..1K) reached: {t10}/{n} ({100.0 * t10 / max(1, n):.2f}%)")
    for k, c in g10_cnt.most_common():
        w = g10_win[k]
        print(f"    {k:16s}: {c:3d} ({100.0 * c / max(1, t10):5.1f}%) -> P(32K) = {100.0 * w / c:5.1f}% ({w}/{c})")
    t9 = sum(g9_cnt.values())
    print(f"  G=9  (16K..512) reached: {t9}/{n} ({100.0 * t9 / max(1, n):.2f}%)")
    for k, c in g9_cnt.most_common():
        w = g9_win[k]
        print(f"    {k:16s}: {c:3d} ({100.0 * c / max(1, t9):5.1f}%) -> P(32K) = {100.0 * w / c:5.1f}% ({w}/{c})")


if __name__ == "__main__":
    main()

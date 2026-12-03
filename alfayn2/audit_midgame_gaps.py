#!/usr/bin/env python3
"""Full-game milestone funnel & side-by-side rung-delta auditor (16K -> 65K) from VRS1 archives."""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO))
from tests.e2e import binary_codecs as bc, oracle_2048 as o2048

MILESTONES = [
    ("16,384", lambda s, mx, b: mx >= 14),
    ("24,320 (Make8K)", lambda s, mx, b: mx >= 15 or s >= 24320),
    ("28,416 (Make4K)", lambda s, mx, b: mx >= 15 or s >= 28416),
    ("30,464 (Make2K)", lambda s, mx, b: mx >= 15 or s >= 30464),
    ("31,488 (Make1K)", lambda s, mx, b: mx >= 15 or s >= 31488),
    ("31,744 (3x4/G10)", lambda s, mx, b: mx >= 15 or (s >= 31744 and 10 in b)),
    ("32,256 (G9)", lambda s, mx, b: mx >= 15 or (s >= 32256 and 10 in b and 9 in b)),
    ("32,512 (G8)", lambda s, mx, b: mx >= 15 or (s >= 32512 and 10 in b and 9 in b and 8 in b)),
    ("32,768 (32K)", lambda s, mx, b: mx >= 15),
    ("49,152 (32K+16K)", lambda s, mx, b: mx >= 16 or (mx >= 15 and 14 in b)),
    ("57,344 (32K+24K)", lambda s, mx, b: mx >= 16 or (mx >= 15 and 14 in b and 13 in b)),
    ("61,440 (32K+28K)", lambda s, mx, b: mx >= 16 or (mx >= 15 and 14 in b and 13 in b and 12 in b)),
    ("65,408 (K9 Boss)", lambda s, mx, b: mx >= 16 or (mx >= 15 and all(e in b for e in range(7, 16)))),
    ("65,536 (65K)", lambda s, mx, b: mx >= 16),
]


def scan_vrs(vrs: Path) -> tuple[int, float, list[int]]:
    n = 0
    counts = [0] * len(MILESTONES)
    total_score = 0
    for g in bc.iter_vrs1_games(vrs, verify_crc=False, decode_plies=True):
        n += 1
        total_score += g.final_score
        hit = [False] * len(MILESTONES)
        b = list(o2048.u64_to_board16(g.init_b0))
        for p in g.plies:
            nb, _, _ = o2048.move(b, p.direction)
            b = list(nb)
            b[p.spawn_cell] = 2 if p.spawn_val_is4 else 1
            mx = max(b)
            s = sum((1 << e) for e in b if e)
            for i, (_, fn) in enumerate(MILESTONES):
                if not hit[i] and fn(s, mx, b):
                    hit[i] = True
        if g.max_tile >= 32768:
            for i in range(9):
                hit[i] = True
        if g.max_tile >= 65536:
            for i in range(len(MILESTONES)):
                hit[i] = True
        for i, h in enumerate(hit):
            if h:
                counts[i] += 1
    return n, total_score / max(1, n), counts


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", type=Path, nargs="+", help="1 or 2 VRS1 archives (base [cand])")
    args = ap.parse_args()
    if len(args.vrs) == 1:
        n, ms, counts = scan_vrs(args.vrs[0])
        print(f"=== FULL MILESTONE FUNNEL: {args.vrs[0].name} (N={n}, mean_score={ms:,.0f}) ===")
        prev = n
        for (name, _), c in zip(MILESTONES, counts):
            print(f"  {name:18s}: {c:4d}/{n} ({100.0*c/max(1,n):6.2f}%) | step pass={100.0*c/max(1,prev):6.2f}% (lost {prev-c:3d})")
            prev = c
    else:
        n1, ms1, c1 = scan_vrs(args.vrs[0])
        n2, ms2, c2 = scan_vrs(args.vrs[1])
        print(f"=== MILESTONE FUNNEL DIFF: {args.vrs[0].name} (mean={ms1:,.0f}) -> {args.vrs[1].name} (mean={ms2:,.0f}, {ms2-ms1:+,.0f}) ===")
        p1, p2 = n1, n2
        for (name, _), a, b in zip(MILESTONES, c1, c2):
            pa, pb = 100.0 * a / max(1, n1), 100.0 * b / max(1, n2)
            sa, sb = 100.0 * a / max(1, p1), 100.0 * b / max(1, p2)
            print(f"  {name:18s}: {pa:6.2f}% -> {pb:6.2f}% ({pb-pa:+6.2f} pp) | step {sa:6.2f}% -> {sb:6.2f}% ({sb-sa:+6.2f} pp)")
            p1, p2 = a, b


if __name__ == "__main__":
    main()

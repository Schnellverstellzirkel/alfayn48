#!/usr/bin/env python3
"""
alfayn2/analyze_rung_gains.py
Exact odometer-rung survival table, Row-A vs Row-B endgame topology adoption rate,
and paired McNemar significance testing for one or two verified VRS1 replay files.
"""
import argparse, math, sys
from pathlib import Path

ROOT = Path("/home/amipo/workspace/alfayn48")
sys.path.insert(0, str(ROOT))
from tests.e2e import binary_codecs as codecs, oracle_2048 as o2048

RUNGS = [
    ("16,384 (16K)", 16384),
    ("24,576 (24K)", 24576),
    ("28,672 (28K)", 28672),
    ("30,720 (30.7K)", 30720),
    ("31,744 (31.7K)", 31744),
    ("32,256 (32.2K)", 32256),
    ("32,512 (32.5K)", 32512),
    ("32,768 (32K)", 32768),
    ("49,152 (48K)", 49152),
    ("57,344 (56K)", 57344),
    ("61,440 (60K)", 61440),
    ("63,488 (62K)", 63488),
    ("64,512 (63K)", 64512),
    ("65,536 (65K)", 65536),
]


def classify_row_ab(board16):
    """Detect whether a board holding {14,13,12,11,10,9,8,7} is in Row A or Row B
    under any D4 symmetry (Row A: [10,9,8,7] monotone; Row B: [10,9,7,8] Tail Rule)."""
    # Check 8 symmetries via simple (row, col) lookup of exponents 14,13,12,11,10,9,8,7
    pos = {}
    for idx, e in enumerate(board16):
        if 7 <= e <= 14:
            if e in pos:
                return None  # duplicate giant
            pos[e] = (idx // 4, idx % 4)
    if len(pos) < 8:
        return None
    # Distance between 9 (512) and 8 (256) vs 9 (512) and 7 (128):
    # Row A: 9 adj 8, 8 adj 7  (d(9,8)==1, d(9,7)==2)
    # Row B: 9 adj 7, 7 adj 8  (d(9,7)==1, d(9,8)==2)
    def dist(a, b):
        return abs(a[0] - b[0]) + abs(a[1] - b[1])
    d98 = dist(pos[9], pos[8])
    d97 = dist(pos[9], pos[7])
    d87 = dist(pos[8], pos[7])
    if d87 == 1:
        if d98 == 1 and d97 >= 2:
            return "Row-A"
        if d97 == 1 and d98 >= 2:
            return "Row-B"
    return "Other"


def top4_wall_intact(board16):
    """True iff 16K(14)-8K(13)-4K(12)-2K(11) form a connected orthogonal chain."""
    pos = {}
    for idx, e in enumerate(board16):
        if 11 <= e <= 14:
            pos.setdefault(e, []).append((idx // 4, idx % 4))
    if any(e not in pos for e in (14, 13, 12, 11)):
        return False
    def adj(a, b):
        return abs(a[0] - b[0]) + abs(a[1] - b[1]) == 1
    return any(
        adj(p14, p13) and adj(p13, p12) and adj(p12, p11)
        for p14 in pos[14] for p13 in pos[13] for p12 in pos[12] for p11 in pos[11]
    )


def analyze_file(path: str):
    n = 0
    rung_hits = [0] * len(RUNGS)
    row_a = row_b = row_other = 0
    row_a_win = row_b_win = row_other_win = 0
    shatter_deaths = 0
    late_deaths = 0
    wins32 = {}
    wins65 = {}
    scores = []

    for g in codecs.iter_vrs1_games(path, verify_crc=True, decode_plies=True):
        n += 1
        scores.append(g.final_score)
        max_sum = 0
        first_m255_cls = None
        board = list(o2048.u64_to_board16(g.init_b0))
        for ply in g.plies:
            nb, _, _ = o2048.move(board, ply.direction)
            board = list(nb)
            board[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
            bsum = sum((1 << e) if e > 0 else 0 for e in board)
            if bsum > max_sum:
                max_sum = bsum
            if first_m255_cls is None and bsum >= 32640 and max(board) == 14:
                cls = classify_row_ab(board)
                if cls is not None:
                    first_m255_cls = cls

        w32 = g.max_tile >= 32768
        w65 = g.max_tile >= 65536
        if not w32 and max_sum >= 32512:
            late_deaths += 1
            if not top4_wall_intact(board):
                shatter_deaths += 1
        wins32[g.seed] = w32
        wins65[g.seed] = w65
        for i, (_, thresh) in enumerate(RUNGS):
            if thresh == 32768:
                hit = w32
            elif thresh == 65536:
                hit = w65
            else:
                hit = max_sum >= thresh
            if hit:
                rung_hits[i] += 1
        if first_m255_cls == "Row-A":
            row_a += 1
            row_a_win += int(w32)
        elif first_m255_cls == "Row-B":
            row_b += 1
            row_b_win += int(w32)
        elif first_m255_cls == "Other":
            row_other += 1
            row_other_win += int(w32)

    return {
        "path": path, "n": n, "rungs": rung_hits, "scores": scores,
        "wins32": wins32, "wins65": wins65,
        "late_deaths": late_deaths, "shatter_deaths": shatter_deaths,
        "row_a": (row_a, row_a_win), "row_b": (row_b, row_b_win), "row_other": (row_other, row_other_win),
    }


def mcnemar_p(b: int, c: int) -> float:
    n = b + c
    if n == 0:
        return 1.0
    k = min(b, c)
    # Exact two-sided binomial p-value
    p = 2.0 * sum(math.comb(n, i) * (0.5 ** n) for i in range(k + 1))
    return min(1.0, p)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", nargs="+", help="1 or 2 VRS1 files to analyze (and paired-compare if 2)")
    args = ap.parse_args()
    res = [analyze_file(p) for p in args.vrs]
    for r in res:
        n = r["n"]
        c32 = sum(r["wins32"].values())
        c65 = sum(r["wins65"].values())
        mean_sc = sum(r["scores"]) / max(n, 1)
        print(f"\n=== {r['path']} (N={n}) ===")
        print(f"P(32,768) = {100*c32/n:.2f}% ({c32}/{n}) | P(65,536) = {100*c65/n:.2f}% ({c65}/{n}) | Mean Score = {mean_sc:,.0f}")
        c325 = r["rungs"][6]
        print(f"Factorization: P(reach 32,512) = {100*c325/n:.2f}% ({c325}/{n}) x P(32K | 32,512) = {100*c32/max(c325,1):.2f}% ({c32}/{c325}) | "
              f">=32.5K wall-shatter deaths = {r['shatter_deaths']}/{r['late_deaths']}")
        ra, raw = r["row_a"]
        rb, rbw = r["row_b"]
        ro, row = r["row_other"]
        tot = ra + rb + ro
        if tot:
            print(f"m=255 Topology Adoption: Row-A={ra}/{tot} ({100*ra/tot:.1f}%, win {100*raw/max(ra,1):.1f}%) | "
                  f"Row-B={rb}/{tot} ({100*rb/tot:.1f}%, win {100*rbw/max(rb,1):.1f}%) | "
                  f"Other={ro}/{tot} ({100*ro/tot:.1f}%, win {100*row/max(ro,1):.1f}%)")
        prev = n
        for (name, _), h in zip(RUNGS, r["rungs"]):
            cond = 100.0 * h / prev if prev else 0.0
            print(f"  {name:16s}: {h:4d}/{n} ({100*h/n:6.2f}%)  [step survival: {cond:6.2f}%]")
            prev = h

    if len(res) == 2:
        a, b = res[0], res[1]
        common = sorted(set(a["wins32"]) & set(b["wins32"]))
        a_only = sum(1 for g in common if a["wins32"][g] and not b["wins32"][g])
        b_only = sum(1 for g in common if b["wins32"][g] and not a["wins32"][g])
        print(f"\n=== PAIRED McNEMAR TEST (N={len(common)} shared seeds, 32K) ===")
        print(f"  A-only wins: {a_only} | B-only wins: {b_only} | Delta = {b_only - a_only:+d} ({100*(b_only-a_only)/len(common):+.2f} pp) | p = {mcnemar_p(a_only, b_only):.4g}")


if __name__ == "__main__":
    main()

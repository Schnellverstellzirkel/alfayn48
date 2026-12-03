#!/usr/bin/env python3
"""Measure Row-A vs Row-B Tail-Rule adoption, DPDF/Snake parity, wall-shatter rate,
and post-32K carry-ladder statistics directly from verified VRS1 replay archives."""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO))
from tests.e2e import binary_codecs as codecs, oracle_2048 as o2048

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


def classify_row_ab(b: list[int]) -> str:
    """Classify an S>=32,640 pre-32K board into DPDF-A, DPDF-B, Snake-A, Snake-B, or Other."""
    for p in D4_PERMS:
        t = [b[i] for i in p]
        # Top row = [14, 13, 12, 11] (16K, 8K, 4K, 2K)
        if t[0] == 14 and t[1] == 13 and t[2] == 12 and t[3] == 11:
            r1 = (t[4], t[5], t[6], t[7])
            if r1 == (10, 9, 8, 7):
                return "DPDF-RowA"
            if r1 == (10, 9, 7, 8):
                return "DPDF-RowB"
            if r1 == (7, 8, 9, 10):
                return "Snake-RowA"
            if r1 == (8, 7, 9, 10):
                return "Snake-RowB"
            if t[4] == 10 and t[5] == 9 and (8 in r1):
                return "DPDF-7-RowB" if t[7] == 8 else "DPDF-7-RowA"
            if t[7] == 10 and t[6] == 9 and (8 in r1):
                return "Snake-7-RowB" if t[4] == 8 else "Snake-7-RowA"
    return "Other/Dynamic"


def is_wall_shatter(b: list[int]) -> bool:
    """Detect shattered top wall at death (16K..2K not orthogonally connected)."""
    pos = {}
    for idx, e in enumerate(b):
        if e in (14, 13, 12, 11):
            pos[e] = (idx // 4, idx % 4)
    if len(pos) < 4:
        return False
    for a, c in ((14, 13), (13, 12), (12, 11)):
        ra, ca = pos[a]
        rc, cc = pos[c]
        if abs(ra - rc) + abs(ca - cc) != 1:
            return True
    return False


def classify_k9(b: list[int]) -> str:
    """Classify an S>=65,408 K=9 board (tiles 15..7) by its exact wall topology."""
    if not all(e in b for e in range(7, 16)):
        return "Not-K9"
    for p in D4_PERMS:
        t = [b[i] for i in p]
        if t[0] == 15 and t[1] == 14 and t[2] == 13 and t[3] == 12:
            if t[4] == 11 and t[5] == 10 and t[6] == 9 and t[7] == 8:
                return "K9-DPDF-2x4"
            if t[7] == 11 and t[6] == 10 and t[5] == 9 and t[4] == 8:
                return "K9-Snake-2x4"
            if t[4] == 11 and t[5] == 10 and t[7] == 9 and t[6] == 8:
                return "K9-DPDF-RowB"
            if t[7] == 11 and t[6] == 10 and t[4] == 9 and t[5] == 8:
                return "K9-Snake-RowB"
        if t[0] == 15 and t[1] == 14 and t[2] == 13 and t[4] == 10 and t[5] == 11 and t[6] == 12 and t[8] == 9:
            if t[12] == 8 and t[13] == 7:
                return "K9-JHook-Cave"
            if t[9] == 8 and t[10] == 7:
                return "K9-Canal-3x3"
    return "K9-Other"


def analyze(path: Path) -> None:
    n = 0
    reach_32512 = 0
    win_32k = 0
    win_65k = 0
    reach_k9 = 0
    shatter_ge325 = 0
    death_ge325 = 0
    ab_counts: dict[str, list[int]] = {}  # label -> [total, won_32k]
    k9_counts: dict[str, list[int]] = {}  # label -> [total, won_65k]
    wins_65k_rows: list[tuple[int, int, int, int, int]] = []

    for gi, g in enumerate(codecs.iter_vrs1_games(path)):
        n += 1
        b = list(o2048.u64_to_board16(g.init_b0))
        max_s = sum((1 << e) for e in b if e)
        max_e = max(b)
        reached_32512_pre = False
        first_ab = None
        first_k9 = None

        for ply in g.plies:
            nb, _, _ = o2048.move(b, ply.direction)
            b = list(nb)
            b[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
            s = sum((1 << e) for e in b if e)
            me = max(b)
            if s > max_s:
                max_s = s
            if me > max_e:
                max_e = me
            if max_e == 14 and s >= 32512:
                reached_32512_pre = True
            if first_ab is None and max_e == 14 and s >= 32640:
                lbl = classify_row_ab(b)
                if lbl in ("DPDF-RowA", "DPDF-RowB", "Snake-RowA", "Snake-RowB"):
                    first_ab = lbl
            if first_k9 is None and max_e == 15 and s >= 65408:
                kl = classify_k9(b)
                if kl != "Not-K9":
                    first_k9 = kl

        w32 = max_e >= 15
        w65 = max_e >= 16
        if reached_32512_pre or w32:
            reach_32512 += 1
        if w32:
            win_32k += 1
        else:
            if reached_32512_pre:
                death_ge325 += 1
                if is_wall_shatter(b):
                    shatter_ge325 += 1
        if first_k9 is not None or w65:
            reach_k9 += 1
            kkey = first_k9 or "K9-Direct"
            k9_counts.setdefault(kkey, [0, 0])
            k9_counts[kkey][0] += 1
            if w65:
                k9_counts[kkey][1] += 1
        if w65:
            win_65k += 1
            wins_65k_rows.append((gi, g.seed, g.final_score, max_s, len(g.plies)))

        if reached_32512_pre:
            key = first_ab or "Other/Dynamic"
            ab_counts.setdefault(key, [0, 0])
            ab_counts[key][0] += 1
            if w32:
                ab_counts[key][1] += 1

    print(f"=== Row-B & Endgame Topology Report: {path.name} ({n} games) ===")
    p_reach = 100.0 * reach_32512 / max(1, n)
    p_cond = 100.0 * win_32k / max(1, reach_32512)
    print(f"  P(32,768) = {100.0*win_32k/max(1,n):.2f}% ({win_32k}/{n}) = P(reach 32,512) {p_reach:.2f}% ({reach_32512}/{n}) x P(32K | 32,512) {p_cond:.2f}% ({win_32k}/{reach_32512})")
    print(f"  P(65,536) = {100.0*win_65k/max(1,n):.2f}% ({win_65k}/{n}) | K=9 entries={reach_k9} -> P(65K | K=9)={100.0*win_65k/max(1,reach_k9):.1f}% | >=32.5K wall-shatter={shatter_ge325}/{death_ge325}")
    print("  First S>=32,640 Pre-32K Row-A vs Row-B Topology:")
    for k in sorted(ab_counts.keys()):
        tot, w = ab_counts[k]
        print(f"    {k:14s}: {tot:3d} ({100.0*tot/max(1,reach_32512):5.1f}%)  ->  P(32K) = {100.0*w/max(1,tot):5.1f}% ({w}/{tot})")
    if k9_counts:
        print("  K=9 (S>=65,408) Entry Topologies -> P(65,536):")
        for k in sorted(k9_counts.keys()):
            tot, w = k9_counts[k]
            print(f"    {k:14s}: {tot:3d} ({100.0*tot/max(1,reach_k9):5.1f}%)  ->  P(65K) = {100.0*w/max(1,tot):5.1f}% ({w}/{tot})")
    if wins_65k_rows:
        print(f"  65,536 Winners ({len(wins_65k_rows)}):")
        for gi, seed, sc, ms, pl in wins_65k_rows[:12]:
            print(f"    G{gi:03d} seed={seed} score={sc:,} max_sum={ms:,} plies={pl:,}")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", nargs="+", type=Path)
    args = ap.parse_args()
    for p in args.vrs:
        analyze(p)

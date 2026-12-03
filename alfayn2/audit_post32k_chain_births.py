#!/usr/bin/env python3
"""Audit post-32K giant-chain birth integrity (F-E, F-E-D, F-E-D-C) & survival rates on VRS1 archives.

Directly measures the effect of Rank-1 Gauge Isomorphism, rank_up_breaks_wall, has_orth_adj L-shape 4K,
and k=4 corner-lock preservation across all post-32K rungs.
"""
from __future__ import annotations

import argparse
import math
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO))
from tests.e2e import binary_codecs as bc, oracle_2048 as o2048

EDGES = [
    (0, 1, 2, 3), (0, 4, 8, 12),
    (3, 2, 1, 0), (3, 7, 11, 15),
    (12, 13, 14, 15), (12, 8, 4, 0),
    (15, 14, 13, 12), (15, 11, 7, 3),
]


def clean_chain(b: list[int], k: int) -> bool:
    return any(all(b[e[j]] == 15 - j for j in range(k)) for e in EDGES)


def has_orth_adj(b: list[int], e1: int, e2: int) -> bool:
    for i, v in enumerate(b):
        if v != e1:
            continue
        r, c = i >> 2, i & 3
        if (c < 3 and b[i + 1] == e2) or (c > 0 and b[i - 1] == e2) or (r < 3 and b[i + 4] == e2) or (r > 0 and b[i - 4] == e2):
            return True
    return False


def fisher_exact_two_sided(a: int, b: int, c: int, d: int) -> float:
    n = a + b + c + d
    if n == 0 or (a + b) == 0 or (c + d) == 0:
        return 1.0
    r1, r2, c1 = a + b, c + d, a + c
    den = math.comb(n, c1)
    p0 = math.comb(r1, a) * math.comb(r2, c) / den
    tot = 0.0
    for x in range(max(0, c1 - r2), min(r1, c1) + 1):
        pr = math.comb(r1, x) * math.comb(r2, c1 - x) / den
        if pr <= p0 * (1.0 + 1e-12):
            tot += pr
    return min(1.0, tot)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", type=Path)
    args = ap.parse_args()

    stats = {
        "16K_birth": {"clean": [0, 0], "dirty": [0, 0]},   # [reached, advanced_to_next]
        "8K_birth":  {"clean": [0, 0], "dirty": [0, 0]},
        "4K_birth":  {"clean": [0, 0], "jhook": [0, 0], "dirty": [0, 0]},
    }
    n_32k = 0
    for g in bc.iter_vrs1_games(args.vrs, verify_crc=False, decode_plies=True):
        if g.max_tile < 32768:
            continue
        n_32k += 1
        b = list(o2048.u64_to_board16(g.init_b0))
        b16 = b8 = b4 = None
        adv16 = adv8 = adv4 = False
        for p in g.plies:
            nb, _, _ = o2048.move(b, p.direction)
            b = list(nb)
            b[p.spawn_cell] = 2 if p.spawn_val_is4 else 1
            if max(b) >= 16:
                adv16 = adv8 = adv4 = True
                break
            if 15 not in b:
                continue
            s = set(b)
            if 14 in s and b16 is None:
                b16 = "clean" if clean_chain(b, 2) else "dirty"
            if 14 in s and 13 in s:
                adv16 = True
                if b8 is None:
                    b8 = "clean" if clean_chain(b, 3) else "dirty"
            if 14 in s and 13 in s and 12 in s:
                adv8 = True
                if b4 is None:
                    if clean_chain(b, 4):
                        b4 = "clean"
                    elif clean_chain(b, 3) and has_orth_adj(b, 13, 12):
                        b4 = "jhook"
                    else:
                        b4 = "dirty"
            if 14 in s and 13 in s and 12 in s and 11 in s:
                adv4 = True
        if b16:
            stats["16K_birth"][b16][0] += 1
            if adv16:
                stats["16K_birth"][b16][1] += 1
        if b8:
            stats["8K_birth"][b8][0] += 1
            if adv8:
                stats["8K_birth"][b8][1] += 1
        if b4:
            stats["4K_birth"][b4][0] += 1
            if adv4:
                stats["4K_birth"][b4][1] += 1

    print(f"=== Post-32K Chain-Birth Integrity & Conditional Survival: {args.vrs.name} (32K={n_32k}) ===")
    for k, d in stats.items():
        tot = sum(v[0] for v in d.values())
        print(f"  {k:10s} (N={tot:3d}):")
        for cls, (cnt, adv) in d.items():
            pct = 100.0 * cnt / max(1, tot)
            sp = 100.0 * adv / max(1, cnt)
            print(f"    {cls:8s}: {cnt:3d} ({pct:5.1f}%) -> next-rung survival = {adv:3d}/{cnt:3d} ({sp:5.1f}%)")
        c_cnt, c_adv = d["clean"]
        nc_cnt = tot - c_cnt
        nc_adv = sum(v[1] for ck, v in d.items() if ck != "clean")
        if c_cnt > 0 and nc_cnt > 0:
            pv = fisher_exact_two_sided(c_adv, c_cnt - c_adv, nc_adv, nc_cnt - nc_adv)
            print(f"    -> clean vs non-clean Fisher exact p = {pv:.3e}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Forensic breakdown of Post-32K rung survival, chain-lock integrity (F / F-E / F-E-D / K9),
and final-1K endgame traps vs midgame deaths from verified VRS1 replay archives."""
from __future__ import annotations

import argparse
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
    for edge in EDGES:
        if all(b[edge[j]] == 15 - j for j in range(k)):
            return True
    return False


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", type=Path)
    args = ap.parse_args()

    rungs: dict[str, list[tuple[int, int, bool, bool, bool, bool]]] = {
        "32K->49K": [],
        "49K->57K": [],
        "57K->61K": [],
        "61K->65K": [],
        "65K+": [],
    }
    n_total = 0
    n_32k = 0
    for gi, g in enumerate(bc.iter_vrs1_games(args.vrs, verify_crc=False, decode_plies=True)):
        n_total += 1
        if g.max_tile < 32768:
            continue
        n_32k += 1
        b = list(o2048.u64_to_board16(g.init_b0))
        for p in g.plies:
            nb, _, _ = o2048.move(b, p.direction)
            b = list(nb)
            b[p.spawn_cell] = 2 if p.spawn_val_is4 else 1
        s = sum((1 << e) for e in b if e)
        mx = max(b)
        c1, c2, c3, c4 = (
            clean_chain(b, 1),
            clean_chain(b, 2),
            clean_chain(b, 3),
            clean_chain(b, 4),
        )
        if g.max_tile >= 65536:
            rungs["65K+"].append((gi, s, c1, c2, c3, c4))
        elif s < 49152:
            rungs["32K->49K"].append((gi, s, c1, c2, c3, c4))
        elif s < 57344:
            rungs["49K->57K"].append((gi, s, c1, c2, c3, c4))
        elif s < 61440:
            rungs["57K->61K"].append((gi, s, c1, c2, c3, c4))
        else:
            rungs["61K->65K"].append((gi, s, c1, c2, c3, c4))

    print(f"=== Post-32K Rung & Chain-Integrity Forensics: {args.vrs.name} (N={n_total}, 32K={n_32k}) ===")
    rem = n_32k
    for key in ("32K->49K", "49K->57K", "57K->61K", "61K->65K", "65K+"):
        rows = rungs[key]
        n = len(rows)
        if key != "65K+":
            pass_n = rem - n
            pass_pct = 100.0 * pass_n / max(1, rem)
            rem = pass_n
        else:
            pass_pct = 100.0 * n / max(1, n_total)
        if not n:
            print(f"  {key:9s}: deaths= 0 | pass={pass_pct:5.1f}%")
            continue
        sub_s = [r[1] for r in rows]
        c1n = sum(r[2] for r in rows)
        c2n = sum(r[3] for r in rows)
        c3n = sum(r[4] for r in rows)
        hi = sum(
            1
            for s in sub_s
            if (key == "32K->49K" and s >= 48128)
            or (key == "49K->57K" and s >= 56320)
            or (key == "57K->61K" and s >= 60416)
            or (key == "61K->65K" and s >= 64512)
        )
        if key == "65K+":
            print(f"  {key:9s}: wins  ={n:2d} ({pass_pct:5.2f}% of N) | S=[{min(sub_s)}..{max(sub_s)}]")
        else:
            print(
                f"  {key:9s}: deaths={n:2d} | pass={pass_pct:5.1f}% | "
                f"F={100*c1n/n:4.1f}% F-E={100*c2n/n:4.1f}% F-E-D={100*c3n/n:4.1f}% | "
                f"final-1K={hi:2d}/{n:2d} ({100*hi/n:4.1f}%) | S=[{min(sub_s)}..{max(sub_s)}]"
            )


if __name__ == "__main__":
    main()

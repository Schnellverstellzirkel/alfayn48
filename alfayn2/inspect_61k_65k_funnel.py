#!/usr/bin/env python3
"""Forensic analyzer for the 61,440 -> 65,536 carry corridor (4K/2K/1K/K6/K7/K9 births & deaths)."""
from __future__ import annotations

import argparse
import sys
from collections import Counter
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


def clean_k(b: list[int], k: int) -> bool:
    return any(all(b[e[j]] == 15 - j for j in range(k)) for e in EDGES)


def ortho_adj(b: list[int], e1: int, e2: int) -> bool:
    for i, v in enumerate(b):
        if v == e1:
            r, c = divmod(i, 4)
            for dr, dc in ((0, 1), (0, -1), (1, 0), (-1, 0)):
                nr, nc = r + dr, c + dc
                if 0 <= nr < 4 and 0 <= nc < 4 and b[4 * nr + nc] == e2:
                    return True
    return False


def analyze(vrs_path: Path) -> None:
    b4k: Counter[str] = Counter()
    b4k_to_2k: Counter[str] = Counter()
    b4k_to_65k: Counter[str] = Counter()
    b2k: Counter[str] = Counter()
    b1k: Counter[str] = Counter()
    b1k_to_65k: Counter[str] = Counter()
    death_bins: Counter[str] = Counter()
    n_total = n_32k = n_65k = 0

    for g in bc.iter_vrs1_games(vrs_path, verify_crc=False, decode_plies=True):
        n_total += 1
        if g.max_tile < 32768:
            continue
        n_32k += 1
        won65 = g.max_tile >= 65536
        if won65:
            n_65k += 1
        b = list(o2048.u64_to_board16(g.init_b0))
        cat4 = cat1 = None
        seen4 = seen2 = seen1 = False
        for p in g.plies:
            nb, _, _ = o2048.move(b, p.direction)
            b = list(nb)
            mx = max(b)
            if mx == 15 and 14 in b and 13 in b and 12 in b and not seen4:
                seen4 = True
                if clean_k(b, 4):
                    cat4 = "straight_4K"
                elif clean_k(b, 3) and ortho_adj(b, 13, 12):
                    cat4 = "L_shape_4K"
                elif clean_k(b, 3):
                    cat4 = "detached_4K"
                else:
                    cat4 = "broken_FED"
                b4k[cat4] += 1
                if won65:
                    b4k_to_65k[cat4] += 1
            if seen4 and mx == 15 and 11 in b and not seen2:
                seen2 = True
                if cat4 is not None:
                    b4k_to_2k[cat4] += 1
                if clean_k(b, 4):
                    if ortho_adj(b, 12, 11):
                        b2k["straight4K_Snake2K"] += 1
                    elif ortho_adj(b, 15, 11):
                        b2k["straight4K_DPDF2K"] += 1
                    else:
                        b2k["straight4K_other2K"] += 1
                else:
                    b2k["non_straight4K_made_2K"] += 1
            if seen2 and mx == 15 and 10 in b and not seen1:
                seen1 = True
                if clean_k(b, 4):
                    if ortho_adj(b, 12, 11) and ortho_adj(b, 11, 10):
                        cat1 = "Snake-6"
                    elif ortho_adj(b, 15, 11) and ortho_adj(b, 11, 10):
                        cat1 = "DPDF-6"
                    else:
                        cat1 = "Split/Other-6"
                elif clean_k(b, 3) and ortho_adj(b, 13, 12):
                    cat1 = "J-Hook-6"
                else:
                    cat1 = "Broken-6"
                b1k[cat1] += 1
                if won65:
                    b1k_to_65k[cat1] += 1
            b[p.spawn_cell] = 2 if p.spawn_val_is4 else 1

        if not won65:
            s = sum((1 << e) for e in b if e)
            if s >= 61440:
                if s < 63488:
                    death_bins["61440..63487 (make 2K)"] += 1
                elif s < 64512:
                    death_bins["63488..64511 (make 1K)"] += 1
                elif s < 65024:
                    death_bins["64512..65023 (K=6)"] += 1
                elif s < 65280:
                    death_bins["65024..65279 (K=7)"] += 1
                elif s < 65408:
                    death_bins["65280..65407 (K=8)"] += 1
                else:
                    death_bins["65408..65535 (K=9)"] += 1

    print(f"=== 61K->65K Birth-Topology Report: {vrs_path.name} (N={n_total}, 32K={n_32k}, 65K={n_65k}) ===")
    print("  4K Birth (rank 3->4):")
    for k, cnt in b4k.most_common():
        c2 = b4k_to_2k[k]
        c65 = b4k_to_65k[k]
        print(f"    {k:18s}: {cnt:3d}  -> made 2K: {c2:3d} ({100*c2/cnt:5.1f}%) | made 65K: {c65:3d} ({100*c65/cnt:5.1f}%)")
    print("  1K Birth (K=6, 64,512):")
    for k, cnt in b1k.most_common():
        c65 = b1k_to_65k[k]
        print(f"    {k:18s}: {cnt:3d}  -> made 65K: {c65:3d} ({100*c65/cnt:5.1f}%)")
    print("  Deaths >= 61,440:")
    for k, cnt in sorted(death_bins.items()):
        print(f"    {k:26s}: {cnt:3d}")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", nargs="+", type=Path)
    args = ap.parse_args()
    for p in args.vrs:
        analyze(p)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Deep VRS1 Scientific Forensics & Conditional Post-32K Survival Ladder (<50 MB RAM).

Computes:
  1. Headline WR metrics with 95% Wilson CIs & Score quantiles (P(32K), P(65K), P(131K), mean/median/max).
  2. Exact Conditional Post-32K Rung Survival Ladder (32K -> 48K -> 56K -> 60K -> 62K -> 63K -> 64K -> 65536).
  3. Real-game Endgame Basin Classification at S >= 32,512 (DPDF vs Snake vs L-3x3 vs Other) & per-basin 32K rate.
  4. Machine-readable JSON output for automatic Figure 10 & paper Table 3 updates.
"""
from __future__ import annotations

import argparse
import json
import math
import statistics
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO))
from tests.e2e import binary_codecs as codecs, oracle_2048 as o2048

WR_P32 = 87.67
WR_P65 = 8.93
WR_SCORE = 785398.0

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


def wilson_ci(k: int, n: int, z: float = 1.96) -> tuple[float, float]:
    if n == 0:
        return (0.0, 0.0)
    p = k / n
    denom = 1.0 + z * z / n
    center = (p + z * z / (2 * n)) / denom
    half = z * math.sqrt((p * (1 - p) + z * z / (4 * n)) / n) / denom
    return (100.0 * max(0.0, center - half), 100.0 * min(1.0, center + half))


def classify_endgame_basin(b: list[int]) -> str:
    """Classify a pre-32K board at S >= 32,512 into DPDF, Snake, L-3x3, or Other (modulo D4)."""
    for perm in D4_PERMS:
        g = [b[i] for i in perm]
        # Top row 14-13-12-11
        if g[0] == 14 and g[1] == 13 and g[2] == 12 and g[3] == 11:
            r1 = g[4:8]
            # Snake: 10 sits under 11 (at col 3), 9 under 12 (at col 2)
            if r1[3] == 10 and (r1[2] == 9 or r1[1] == 9):
                return "Snake"
            # DPDF: 10 sits under 14 (at col 0), 9 under 13 (at col 1)
            if r1[0] == 10 and (r1[1] == 9 or r1[2] == 9):
                return "DPDF"
            # Partial Snake / DPDF by position of 10
            if 10 in r1:
                idx10 = r1.index(10)
                return "Snake" if idx10 >= 2 else "DPDF"
        # L-3x3 corner block: 14-13-12 in row 0, 11 under 12 or 14
        if g[0] == 14 and g[1] == 13 and g[2] == 12 and (g[4] == 11 or g[6] == 11):
            return "L-3x3"
    return "Other"


def analyze_vrs(vrs_path: str, json_out: str | None = None) -> dict:
    milestones = [
        ("16K", 16384),
        ("32K", 32768),
        ("48K", 49152),
        ("56K", 57344),
        ("60K", 61440),
        ("62K", 63488),
        ("63K", 64512),
        ("64K", 65024),
        ("65536", 65536),
        ("81K", 81920),
        ("98K", 98304),
        ("114K", 114688),
        ("131072", 131072),
    ]
    reached = {name: 0 for name, _ in milestones}
    basins = {k: [0, 0] for k in ("DPDF", "Snake", "L-3x3", "Other")}  # [entered, won_32k]
    scores = []
    p4_cnt = 0
    ply_cnt = 0
    n = 0

    for g in codecs.iter_vrs1_games(vrs_path):
        n += 1
        b = list(o2048.u64_to_board16(g.init_b0))
        max_sum = sum((1 << e) for e in b if e)
        max_tile_exp = max(b)
        basin = None

        for ply in g.plies:
            ply_cnt += 1
            if ply.spawn_val_is4:
                p4_cnt += 1
            nb, _, _ = o2048.move(b, ply.direction)
            b = list(nb)
            b[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
            s = sum((1 << e) for e in b if e)
            if s > max_sum:
                max_sum = s
            me = max(b)
            if me > max_tile_exp:
                max_tile_exp = me
            if basin is None and max_tile_exp == 14 and s >= 32512:
                basin = classify_endgame_basin(b)

        won_32k = max_tile_exp >= 15
        won_65k = max_tile_exp >= 16
        won_131k = max_tile_exp >= 17
        scores.append(g.final_score)

        for name, thresh in milestones:
            if name == "65536":
                hit = won_65k
            elif name == "131072":
                hit = won_131k
            elif name == "32K":
                hit = won_32k
            elif name == "16K":
                hit = max_tile_exp >= 14
            elif name in ("81K", "98K", "114K"):
                hit = won_65k and (max_sum >= thresh or won_131k)
            else:
                hit = won_32k and (max_sum >= thresh or won_65k)
            if hit:
                reached[name] += 1

        if basin is not None:
            basins[basin][0] += 1
            if won_32k:
                basins[basin][1] += 1

    mean_sc = sum(scores) / max(1, n)
    med_sc = statistics.median(scores) if scores else 0.0
    max_sc = max(scores) if scores else 0
    p32 = 100.0 * reached["32K"] / max(1, n)
    p65 = 100.0 * reached["65536"] / max(1, n)
    lo32, hi32 = wilson_ci(reached["32K"], n)
    lo65, hi65 = wilson_ci(reached["65536"], n)

    print(f"=== DEEP SCIENTIFIC FORENSICS: {vrs_path} ({n} games) ===")
    print(f"  P(32,768)   = {p32:6.2f}% ({reached['32K']:3d}/{n})  95% CI [{lo32:.2f}%, {hi32:.2f}%]  (vs WR {WR_P32:.2f}%: {p32-WR_P32:+.2f} pts)")
    print(f"  P(65,536)   = {p65:6.2f}% ({reached['65536']:3d}/{n})  95% CI [{lo65:.2f}%, {hi65:.2f}%]  (vs WR {WR_P65:.2f}%: {p65-WR_P65:+.2f} pts)")
    print(f"  P(131,072)  = {100.0*reached['131072']/max(1,n):6.2f}% ({reached['131072']:3d}/{n})")
    print(f"  mean_score  = {mean_sc:9.1f}  (median={med_sc:,.0f}, max={max_sc:,d})  (vs WR {WR_SCORE:.0f}: {mean_sc-WR_SCORE:+.1f})")
    print(f"  empirical_p4= {p4_cnt / max(1, ply_cnt):.5f}  ({p4_cnt:,d} / {ply_cnt:,d} plies)")

    print("\n  Conditional Milestone Survival Ladder:")
    prev_cnt = n
    prev_name = "Start"
    ladder = []
    for name, _ in milestones:
        cnt = reached[name]
        cond = 100.0 * cnt / max(1, prev_cnt)
        abs_p = 100.0 * cnt / max(1, n)
        print(f"    {prev_name:6s} -> {name:6s}: {cnt:3d}/{prev_cnt:3d}  cond={cond:6.2f}%  |  cum={abs_p:6.2f}%")
        ladder.append({"from": prev_name, "to": name, "count": cnt, "cond_pct": round(cond, 2), "cum_pct": round(abs_p, 2)})
        prev_cnt = cnt
        prev_name = name

    tot_ent = sum(v[0] for v in basins.values())
    print(f"\n  Real-Play Pre-32K Endgame Basin Classification (first entry S >= 32,512; {tot_ent} games):")
    for k, (ent, won) in basins.items():
        if ent:
            print(f"    {k:8s}: {ent:3d} ({100.0*ent/max(1,tot_ent):5.1f}% of entries)  ->  P(32,768 | {k}) = {100.0*won/ent:6.2f}% ({won}/{ent})")

    out = {
        "vrs": vrs_path,
        "games": n,
        "p32768": round(p32, 3),
        "p32768_ci": [round(lo32, 3), round(hi32, 3)],
        "p65536": round(p65, 3),
        "p65536_ci": [round(lo65, 3), round(hi65, 3)],
        "p131072": round(100.0 * reached["131072"] / max(1, n), 3),
        "mean_score": round(mean_sc, 1),
        "median_score": round(med_sc, 1),
        "max_score": max_sc,
        "empirical_p4": round(p4_cnt / max(1, ply_cnt), 5),
        "ladder": ladder,
        "basins": {k: {"entered": v[0], "won_32k": v[1], "rate_pct": round(100.0 * v[1] / max(1, v[0]), 2)} for k, v in basins.items()},
    }
    if json_out:
        Path(json_out).write_text(json.dumps(out, indent=2) + "\n")
    return out


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs")
    ap.add_argument("--json-out", default=None)
    args = ap.parse_args()
    analyze_vrs(args.vrs, args.json_out)

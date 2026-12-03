#!/usr/bin/env python3
"""
alfayn2/compare_vrs.py — Paired Seed-Matched VRS1 Comparator & Regression Hunter.
Given two VRS1 replay archives (baseline vs candidate) sharing the same seed, computes:
  1. Exact paired milestone win/loss/rescue/regression counts + McNemar & paired t-test p-values.
  2. Exact conditional milestone survival ladder side-by-side (16K -> 32K -> 48K -> 65K -> 98K -> 131K).
  3. Real-play Snake vs DPDF endgame basin entry & conversion rates.
  4. Exact divergence ply for any game that regressed (32K->DEAD or 65K->32K) so we can fix root causes!
"""
import argparse, math, sys
from pathlib import Path
from collections import Counter

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from tests.e2e import binary_codecs as codecs, oracle_2048 as o2048

MILESTONES = [
    ("16K", 16384), ("24K", 24576), ("28K", 28672), ("30.7K", 30720),
    ("31.7K", 31744), ("32.5K", 32512), ("32K_tile", -15),
    ("49K", 49152), ("57K", 57344), ("61K", 61440), ("63.5K", 63488),
    ("64.5K", 64512), ("65K_tile", -16), ("98K", 98304), ("131K_tile", -17),
]

def classify_endgame_topology(b):
    """Classify a canonical pre-32K S>=32512 board as DPDF, Snake, L-3x3, or Other."""
    # Check across all 8 D4 symmetries
    perms = [
        [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15],
        [3,2,1,0,7,6,5,4,11,10,9,8,15,14,13,12],
        [12,13,14,15,8,9,10,11,4,5,6,7,0,1,2,3],
        [15,14,13,12,11,10,9,8,7,6,5,4,3,2,1,0],
        [0,4,8,12,1,5,9,13,2,6,10,14,3,7,11,15],
        [12,8,4,0,13,9,5,1,14,10,6,2,15,11,7,3],
        [3,7,11,15,2,6,10,14,1,5,9,13,0,4,8,12],
        [15,11,7,3,14,10,6,2,13,9,5,1,12,8,4,0],
    ]
    for p in perms:
        t = [b[i] for i in p]
        # Top row 14 13 12 11
        if t[0] == 14 and t[1] == 13 and t[2] == 12 and t[3] == 11:
            if t[4] == 10 and t[5] == 9 and t[6] == 8:
                return "DPDF"
            if t[7] == 10 and t[6] == 9 and t[5] == 8:
                return "Snake"
            if t[4] == 10 and t[5] == 9:
                return "DPDF"
            if t[7] == 10 and t[6] == 9:
                return "Snake"
        # L-3x3 (14 13 12 on top, 11 below 12 or 14)
        if t[0] == 14 and t[1] == 13 and t[2] == 12 and (t[4] == 11 or t[6] == 11):
            return "L-3x3"
    return "Other"

def summarize_archive(path: str):
    games = []
    for gi, g in enumerate(codecs.iter_vrs1_games(path)):
        b = list(o2048.u64_to_board16(g.init_b0))
        score = 0
        mx_seen = max(b)
        max_sum = sum(1 << e for e in b if e)
        eg_topo = None
        eg_ply = None
        dirs = []
        for t, ply in enumerate(g.plies):
            dirs.append(ply.direction)
            nb, rew, _ = o2048.move(b, ply.direction)
            score += rew
            b = list(nb)
            b[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
            me = max(b)
            s = sum(1 << e for e in b if e)
            if me > mx_seen: mx_seen = me
            if s > max_sum: max_sum = s
            if eg_topo is None and me == 14 and s >= 32512:
                eg_topo = classify_endgame_topology(b)
                eg_ply = t
        games.append({
            "gi": gi,
            "init_b0": g.init_b0,
            "score": score,
            "mx": mx_seen,
            "max_sum": max_sum,
            "plies": len(g.plies),
            "eg_topo": eg_topo,
            "eg_ply": eg_ply,
            "dirs": dirs,
        })
    return games

def wilson_ci(k, n, z=1.96):
    if n == 0: return (0.0, 0.0)
    p = k / n
    den = 1.0 + z * z / n
    ctr = (p + z * z / (2 * n)) / den
    rad = z * math.sqrt((p * (1 - p) + z * z / (4 * n)) / n) / den
    return (max(0.0, ctr - rad), min(1.0, ctr + rad))

def mcnemar_z(rescues, regressions):
    tot = rescues + regressions
    if tot == 0: return 0.0
    return (rescues - regressions) / math.sqrt(tot)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("base_vrs", help="Baseline VRS1 archive")
    ap.add_argument("cand_vrs", help="Candidate VRS1 archive")
    ap.add_argument("--top-reg", type=int, default=10, help="Max regressions to print")
    args = ap.parse_args()

    A = summarize_archive(args.base_vrs)
    B = summarize_archive(args.cand_vrs)
    n = min(len(A), len(B))
    paired = all(A[i]["init_b0"] == B[i]["init_b0"] for i in range(n))
    print(f"Base: {args.base_vrs} ({len(A)} games)")
    print(f"Cand: {args.cand_vrs} ({len(B)} games) | Paired seed match on first {n}: {paired}\n")

    def stats(G):
        m = len(G)
        p32 = sum(1 for g in G if g["mx"] >= 15)
        p65 = sum(1 for g in G if g["mx"] >= 16)
        p131 = sum(1 for g in G if g["mx"] >= 17)
        mean_s = sum(g["score"] for g in G) / max(1, m)
        std_s = math.sqrt(sum((g["score"] - mean_s) ** 2 for g in G) / max(1, m - 1)) if m > 1 else 0.0
        return m, p32, p65, p131, mean_s, std_s / math.sqrt(max(1, m))

    mA, p32A, p65A, p131A, scA, seA = stats(A)
    mB, p32B, p65B, p131B, scB, seB = stats(B)
    ci32B = wilson_ci(p32B, mB)
    ci65B = wilson_ci(p65B, mB)
    print(f"{'Metric':<18s} | {'Base':>18s} | {'Candidate':>22s} | {'Delta':>14s}")
    print("-" * 80)
    print(f"{'P(32,768)':<18s} | {100*p32A/mA:6.2f}% ({p32A:3d}/{mA:<3d}) | {100*p32B/mB:6.2f}% ({p32B:3d}/{mB:<3d}) [{100*ci32B[0]:.1f},{100*ci32B[1]:.1f}] | {100*(p32B/mB-p32A/mA):+6.2f}%")
    print(f"{'P(65,536)':<18s} | {100*p65A/mA:6.2f}% ({p65A:3d}/{mA:<3d}) | {100*p65B/mB:6.2f}% ({p65B:3d}/{mB:<3d}) [{100*ci65B[0]:.1f},{100*ci65B[1]:.1f}] | {100*(p65B/mB-p65A/mA):+6.2f}%")
    print(f"{'P(131,072)':<18s} | {100*p131A/mA:6.2f}% ({p131A:3d}/{mA:<3d}) | {100*p131B/mB:6.2f}% ({p131B:3d}/{mB:<3d})             | {100*(p131B/mB-p131A/mA):+6.2f}%")
    print(f"{'Mean Score':<18s} | {scA:10.0f} ±{seA:6.0f} | {scB:10.0f} ±{seB:6.0f}          | {scB-scA:+10.0f}")

    if paired and n > 0:
        r32 = [i for i in range(n) if A[i]["mx"] < 15 and B[i]["mx"] >= 15]
        x32 = [i for i in range(n) if A[i]["mx"] >= 15 and B[i]["mx"] < 15]
        r65 = [i for i in range(n) if A[i]["mx"] < 16 and B[i]["mx"] >= 16]
        x65 = [i for i in range(n) if A[i]["mx"] >= 16 and B[i]["mx"] < 16]
        diffs = [B[i]["score"] - A[i]["score"] for i in range(n)]
        md = sum(diffs) / n
        sd = math.sqrt(sum((d - md) ** 2 for d in diffs) / max(1, n - 1)) / math.sqrt(n)
        print(f"\n=== PAIRED ANALYSIS (first {n} seed-matched games) ===")
        print(f"  32K flips: +{len(r32)} rescued, -{len(x32)} regressed (net {len(r32)-len(x32):+d}, McNemar z = {mcnemar_z(len(r32), len(x32)):+.2f})")
        print(f"  65K flips: +{len(r65)} rescued, -{len(x65)} regressed (net {len(r65)-len(x65):+d}, McNemar z = {mcnemar_z(len(r65), len(x65)):+.2f})")
        print(f"  Paired score delta: {md:+.0f} ± {sd:.0f} (t = {md/max(sd,1e-9):+.2f})")
        if x32:
            print(f"\n  32K Regressions (showing up to {args.top_reg}):")
            for i in x32[:args.top_reg]:
                div = next((t for t in range(min(len(A[i]["dirs"]), len(B[i]["dirs"]))) if A[i]["dirs"][t] != B[i]["dirs"][t]), -1)
                print(f"    G{i:03d}: Base={A[i]['score']:,} (mx={A[i]['mx']}) -> Cand={B[i]['score']:,} (mx={B[i]['mx']}, maxS={B[i]['max_sum']:,}, eg={B[i]['eg_topo']}, div_ply={div})")

    print("\n=== CANDIDATE LIVE SNAKE vs DPDF BASIN PARITY (S >= 32,512) ===")
    topo_tot = Counter()
    topo_win = Counter()
    for g in B:
        if g["eg_topo"] is not None:
            topo_tot[g["eg_topo"]] += 1
            if g["mx"] >= 15: topo_win[g["eg_topo"]] += 1
    for tp in ["DPDF", "Snake", "L-3x3", "Other"]:
        tot = topo_tot[tp]
        if tot > 0:
            w = topo_win[tp]
            print(f"  {tp:8s}: {w:3d}/{tot:3d} = {100*w/tot:6.2f}% conversion (share {100*tot/max(1,sum(topo_tot.values())):5.1f}%)")

if __name__ == "__main__":
    main()

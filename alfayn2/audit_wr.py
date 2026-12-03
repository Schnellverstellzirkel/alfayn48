#!/usr/bin/env python3
"""Lightweight (<100 MB RAM) WR Diagnostic & Game-by-Game Forensics Suite for VRS1 archives."""
import math
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO))
from tests.e2e import binary_codecs as codecs, oracle_2048 as o2048

CORNERS = {0, 3, 12, 15}
ADJ = {0: (1, 4), 3: (2, 7), 12: (8, 13), 15: (11, 14)}
WR_P32 = 87.67
WR_P65 = 8.93
WR_SCORE = 785398.0


def bsum(b):
    return sum((1 << e) if e else 0 for e in b)


def apply_ghi(b):
    me = max(b)
    if me <= 14:
        return list(b)
    pres = set(b)
    gap = 14
    while gap >= 1 and gap in pres:
        gap -= 1
    return [(e - 1 if e > gap else e) for e in b]


def wilson_ci(k, n, z=1.96):
    if n == 0:
        return (0.0, 0.0)
    p = k / n
    denom = 1.0 + z * z / n
    center = (p + z * z / (2 * n)) / denom
    half = z * math.sqrt((p * (1 - p) + z * z / (4 * n)) / n) / denom
    return (100.0 * max(0.0, center - half), 100.0 * min(1.0, center + half))


def audit(vrs_path: str):
    n = 0
    c16 = c32 = c65 = c131 = 0
    scores = []
    pre_bins = {
        "<16384": 0,
        "16384..23551": 0,
        "23552..24575 (st13)": 0,
        "24576..26879": 0,
        "26880..28671 (st12)": 0,
        "28672..30719 (st11)": 0,
        "30720..31743 (nwm)": 0,
        "31744..32511 (uni8)": 0,
        ">=32512 (uni8+VHT2)": 0,
    }
    post_real = {
        "32768..49151 (16k)": [0, 0],
        "49152..57343 ( 8k)": [0, 0],
        "57344..61439 ( 4k)": [0, 0],
        "61440..63487 ( 2k)": [0, 0],
        "63488..64511 ( 1k)": [0, 0],
        "64512..65535 (512)": [0, 0],
        ">=65536 (WON 65K!)": [0, 0],
    }
    post_eff = {"<28672": 0, "28672..30719": 0, "30720..31743": 0, "31744..32511": 0, ">=32512": 0}
    per_game = {}

    for gi, g in enumerate(codecs.iter_vrs1_games(vrs_path)):
        b = list(o2048.u64_to_board16(g.init_b0))
        for ply in g.plies:
            nb, _, _ = o2048.move(b, ply.direction)
            b = list(nb)
            b[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
        n += 1
        me = max(b)
        s = bsum(b)
        sc = g.final_score
        scores.append(sc)
        per_game[g.seed] = (me, s, sc)
        if me >= 14: c16 += 1
        if me >= 15: c32 += 1
        if me >= 16: c65 += 1
        if me >= 17: c131 += 1

        if me < 15:
            if s < 16384: pre_bins["<16384"] += 1
            elif s < 23552: pre_bins["16384..23551"] += 1
            elif s < 24576: pre_bins["23552..24575 (st13)"] += 1
            elif s < 26880: pre_bins["24576..26879"] += 1
            elif s < 28672: pre_bins["26880..28671 (st12)"] += 1
            elif s < 30720: pre_bins["28672..30719 (st11)"] += 1
            elif s < 31744: pre_bins["30720..31743 (nwm)"] += 1
            elif s < 32512: pre_bins["31744..32511 (uni8)"] += 1
            else: pre_bins[">=32512 (uni8+VHT2)"] += 1
        else:
            p15 = [i for i, e in enumerate(b) if e == 15]
            off_c = int(me == 15 and not any(i in CORNERS for i in p15))
            if me >= 16: k = ">=65536 (WON 65K!)"
            elif s < 49152: k = "32768..49151 (16k)"
            elif s < 57344: k = "49152..57343 ( 8k)"
            elif s < 61440: k = "57344..61439 ( 4k)"
            elif s < 63488: k = "61440..63487 ( 2k)"
            elif s < 64512: k = "63488..64511 ( 1k)"
            else: k = "64512..65535 (512)"
            post_real[k][0] += 1
            post_real[k][1] += off_c
            if me == 15:
                se = bsum(apply_ghi(b))
                if se < 28672: post_eff["<28672"] += 1
                elif se < 30720: post_eff["28672..30719"] += 1
                elif se < 31744: post_eff["30720..31743"] += 1
                elif se < 32512: post_eff["31744..32511"] += 1
                else: post_eff[">=32512"] += 1

    mean_sc = sum(scores) / max(1, n)
    p32 = 100.0 * c32 / max(1, n)
    p65 = 100.0 * c65 / max(1, n)
    lo32, hi32 = wilson_ci(c32, n)
    lo65, hi65 = wilson_ci(c65, n)

    print(f"=== WR AUDIT: {vrs_path} ({n} games) ===")
    print(f"  P(16384)   = {100.0*c16/n:6.2f}% ({c16}/{n})")
    print(f"  P(32768)   = {p32:6.2f}% ({c32}/{n})  95% CI [{lo32:.2f}%, {hi32:.2f}%]  (vs WR {WR_P32:.2f}%: {p32-WR_P32:+.2f} pts)")
    print(f"  P(65536)   = {p65:6.2f}% ({c65}/{n})  95% CI [{lo65:.2f}%, {hi65:.2f}%]  (vs WR {WR_P65:.2f}%: {p65-WR_P65:+.2f} pts)")
    print(f"  mean_score = {mean_sc:9.1f}  (vs WR {WR_SCORE:.0f}: {mean_sc-WR_SCORE:+.1f})")
    print("\n  Pre-32K Deaths:")
    for k, v in pre_bins.items():
        if v:
            print(f"    {k:22s}: {v:3d} ({100.0*v/n:5.2f}%)")
    if c32 > 0:
        print(f"\n  Post-32K Breakdown ({c32} games):")
        for k, (cnt, off_c) in post_real.items():
            if cnt:
                print(f"    {k:22s}: {cnt:3d} ({100.0*cnt/c32:5.1f}% of 32k+) | 32k_off_corner={off_c}")
        print(f"  Post-32K Deaths by sum_eff: {post_eff}")
    return per_game


if __name__ == "__main__":
    p1 = sys.argv[1]
    g1 = audit(p1)
    if len(sys.argv) >= 3:
        print()
        g2 = audit(sys.argv[2])
        common = set(g1.keys()) & set(g2.keys())
        if common:
            w1 = sum(1 for s in common if g1[s][0] >= 15 and g2[s][0] < 15)
            w2 = sum(1 for s in common if g2[s][0] >= 15 and g1[s][0] < 15)
            d_sc = sum(g2[s][2] - g1[s][2] for s in common) / len(common)
            print(f"\n=== PAIRED DIFF ({len(common)} common seeds) ===")
            print(f"  32K gained: +{w2}, lost: -{w1} (net {w2-w1:+d} = {100.0*(w2-w1)/len(common):+.2f} pts) | delta_score={d_sc:+.1f}")

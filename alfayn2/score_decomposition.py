#!/usr/bin/env python3
"""Exact giant-chain survival ladder & score-contribution decomposition for VRS1 replays."""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from tests.e2e import binary_codecs as bc, oracle_2048 as o2048


LADDER_LABELS = [
    "00: <16K (pre-16K)",
    "01: 16K (need 32K)",
    "02: 32K (need +16K)",
    "03: 32K+16K (need +8K)",
    "04: +8K (need +4K)",
    "05: +4K (need +2K)",
    "06: +2K (need +1K)",
    "07: +1K (need +512)",
    "08: +512 (need +256)",
    "09: +256 (need +128)",
    "10: K9 (+128 -> 65K!)",
    "11: 65,536 (need +16K)",
    "12: 65K+16K (need +32K)",
    "13: 65K+32K (98K+)",
    "14: 131,072 WIN!",
]


def classify_rung(b: list[int]) -> int:
    s = set(b)
    if 17 in s:
        return 14
    if 16 in s:
        if 15 in s:
            return 13
        if 14 in s:
            return 12
        return 11
    if 15 in s:
        r = 2
        for exp in (14, 13, 12, 11, 10, 9, 8, 7):
            if exp in s:
                r += 1
            else:
                break
        return r
    if 14 in s:
        return 1
    return 0


def analyze(path: str) -> None:
    vrs = bc.unpack_vrs1(open(path, "rb").read())
    games = vrs.games
    n = len(games)
    reached = [0] * len(LADDER_LABELS)
    died_at = [0] * len(LADDER_LABELS)
    corner_lost = [0] * len(LADDER_LABELS)
    scores_by_rung: list[list[int]] = [[] for _ in LADDER_LABELS]
    top_games = []

    for gi, g in enumerate(games):
        b = list(o2048.u64_to_board16(g.init_b0))
        best_r = classify_rung(b)
        max_sum = sum((1 << x) if x else 0 for x in b)
        for p in g.plies:
            nb = o2048.move(b, p.direction)[0]
            b = list(nb)
            b[p.spawn_cell] = 2 if p.spawn_val_is4 else 1
            r = classify_rung(b)
            if r > best_r:
                best_r = r
            s = sum((1 << x) if x else 0 for x in b)
            if s > max_sum:
                max_sum = s
        for k in range(best_r + 1):
            reached[k] += 1
        died_at[best_r] += 1
        scores_by_rung[best_r].append(g.final_score)
        me = max(b)
        if not (b[0] == me or b[3] == me or b[12] == me or b[15] == me):
            corner_lost[best_r] += 1
        top_games.append((g.final_score, gi, g.seed, g.max_tile, max_sum, len(g.plies)))

    total_mean = sum(g.final_score for g in games) / n
    p16 = reached[1] / n * 100.0
    p32 = reached[2] / n * 100.0
    p65 = reached[11] / n * 100.0
    p98 = reached[13] / n * 100.0
    p131 = reached[14] / n * 100.0

    print(f"=== SCORE & SURVIVAL LADDER: {Path(path).name} (N={n}) ===")
    print(
        f"  P(16K)={p16:.2f}% | P(32K)={p32:.2f}% | P(65K)={p65:.2f}% | "
        f"P(65K+32K)={p98:.2f}% | P(131K)={p131:.2f}% | mean_score={total_mean:,.1f}\n"
    )
    print(f"{'Rung':25s} | {'Reach':>5s} {'(%All)':>7s} | {'Die':>4s} {'P(adv)':>7s} {'CLost':>5s} | {'MeanSc':>10s} {'E[Sc]Cntr':>10s}")
    print("-" * 88)
    for k, lbl in enumerate(LADDER_LABELS):
        r = reached[k]
        d = died_at[k]
        if r == 0 and d == 0:
            continue
        nxt = reached[k + 1] if k + 1 < len(LADDER_LABELS) else 0
        adv = (100.0 * nxt / r) if (r > 0 and k + 1 < len(LADDER_LABELS)) else 0.0
        msc = (sum(scores_by_rung[k]) / d) if d > 0 else 0.0
        cntr = sum(scores_by_rung[k]) / n
        print(
            f"{lbl:25s} | {r:5d} {100*r/n:6.2f}% | {d:4d} {adv:6.1f}% {corner_lost[k]:5d} | "
            f"{msc:10,.0f} {cntr:10,.0f}"
        )

    top_games.sort(reverse=True)
    print("\nTop 5 Games:")
    for sc, gi, sd, mt, ms, pl in top_games[:5]:
        print(f"  G{gi:03d} (seed={sd}): score={sc:10,d} | max_tile={mt:6d} | max_sum={ms:6d} | plies={pl:6d}")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", help="Path to VRS1 archive")
    args = ap.parse_args()
    analyze(args.vrs)


if __name__ == "__main__":
    main()

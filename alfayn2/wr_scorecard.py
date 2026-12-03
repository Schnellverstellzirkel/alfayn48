#!/usr/bin/env python3
"""Canonical 4x4 2048 World-Record Scorecard against published prior art."""
from __future__ import annotations

import argparse
import math
import sys
from pathlib import Path

import numpy as np

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO))
from tests.e2e import binary_codecs as codecs

WR_LIVE = {"p32": 87.67, "p65": 8.93, "score": 785398.0}
WR_DESK = {"p32": 86.10, "p65": 8.40, "score": 772353.0}
TARGET = {"p32": 88.50, "p65": 12.50, "score": 890000.0}


def wilson(k: int, n: int, z: float = 1.96) -> tuple[float, float]:
    p = k / max(1, n)
    den = 1.0 + z * z / max(1, n)
    ctr = (p + z * z / (2 * max(1, n))) / den
    rad = z * math.sqrt((p * (1 - p) + z * z / (4 * max(1, n))) / max(1, n)) / den
    return 100.0 * max(0.0, ctr - rad), 100.0 * min(1.0, ctr + rad)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", type=Path, help="Path to VRS1 archive")
    args = ap.parse_args()

    n = c16 = c32 = c65 = c131 = 0
    scores = []
    for g in codecs.iter_vrs1_games(args.vrs, verify_crc=True, decode_plies=False):
        n += 1
        if g.max_tile >= 16384: c16 += 1
        if g.max_tile >= 32768: c32 += 1
        if g.max_tile >= 65536: c65 += 1
        if g.max_tile >= 131072: c131 += 1
        scores.append(float(g.final_score))

    p32 = 100.0 * c32 / n
    p65 = 100.0 * c65 / n
    ci32 = wilson(c32, n)
    ci65 = wilson(c65, n)
    ms = float(np.mean(scores))
    se = float(np.std(scores, ddof=1) / math.sqrt(n)) if n > 1 else 0.0
    med = float(np.median(scores))
    mx = int(max(scores))

    print(f"=== ALFAYN-48 WORLD-RECORD SCORECARD: {args.vrs.name} (N={n}, CRC32=PASS) ===")
    print(f"  P(16,384) = {100.0*c16/n:6.2f}% ({c16}/{n}) | P(131,072) = {100.0*c131/n:5.2f}% ({c131}/{n}) | median={med:,.0f} | max={mx:,}\n")
    rows = [
        ("P(32,768)", f"{p32:6.2f}% [{ci32[0]:.2f},{ci32[1]:.2f}]", WR_LIVE["p32"], p32 - WR_LIVE["p32"], TARGET["p32"], "%"),
        ("P(65,536)", f"{p65:6.2f}% [{ci65[0]:.2f},{ci65[1]:.2f}]", WR_LIVE["p65"], p65 - WR_LIVE["p65"], TARGET["p65"], "%"),
        ("Mean Score", f"{ms:9,.0f} ± {1.96*se:6,.0f}", WR_LIVE["score"], ms - WR_LIVE["score"], TARGET["score"], ""),
    ]
    all_wr = True
    for name, val, wr, dlt, tgt, unit in rows:
        beat = dlt > 0
        all_wr = all_wr and beat
        tag = "NEW WR!" if beat else "below WR"
        if unit == "%":
            print(f"  {name:11s}: {val:26s} | Live WR {wr:6.2f}% | delta {dlt:+6.2f} pp | target >{tgt:.1f}% | [{tag}]")
        else:
            print(f"  {name:11s}: {val:26s} | Live WR {wr:8,.0f} | delta {dlt:+8,.0f} | target >{tgt:,.0f} | [{tag}]")
    print(f"\n  OVERALL TRIPLE-CROWN STATUS: {'ALL 3 WORLD RECORDS BEATEN!' if all_wr else 'IN PROGRESS'}")


if __name__ == "__main__":
    main()

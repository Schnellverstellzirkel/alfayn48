#!/usr/bin/env python3
"""Parse & analyze exact 18-probe output from the 625.95B Complete 3x4 Free-1K solve (g10_3x4_pre_probes.txt).

Prints:
  1. 3x4 Spatial Heatmap of exact P(32,768) across all 12 placements of 1024 at S=31,746.
  2. Best & worst 1024 cells, DPDF-5(1,0) vs Snake-5(1,3) parity delta, and Row-1 vs Row-2 vs Row-3 decay.
  3. Side-by-side milestone jump vs Dynamic G=8 (47.32B) and Dynamic G=9 (93.59B).
  4. Ready-to-insert Markdown table for Section 3.5 of ALFAYN48_SCIENTIFIC_REPORT.md.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

NAMES = [
    "DPDF5(1,0)-31746", "Row1-Mid1(1,1)-31746", "Row1-Mid2(1,2)-31746", "Snake5(1,3)-31746",
    "Row2-C0(2,0)-31746", "Row2-C1(2,1)-31746", "Row2-C2(2,2)-31746", "Row2-C3(2,3)-31746",
    "Row3-C0(3,0)-31746", "Row3-C1(3,1)-31746", "Row3-C2(3,2)-31746", "Row3-C3(3,3)-31746",
    "DPDF6-32258", "Snake6-32258", "DPDF7A-32514", "Snk7B-32514", "DPDF8A-32642", "Snk8A-32642",
]

PRIOR_G8 = {"DPDF6-32258": None, "Snake6-32258": None, "DPDF7A-32514": 85.15, "Snk7B-32514": 85.67, "DPDF8A-32642": 86.89, "Snk8A-32642": 86.88}
PRIOR_G9 = {"DPDF6-32258": 68.80, "Snake6-32258": 54.00, "DPDF7A-32514": 85.08, "Snk7B-32514": 79.00, "DPDF8A-32642": 86.82, "Snk8A-32642": 86.87}


def parse_probes(path: Path) -> list[tuple[str, float]]:
    rows: list[tuple[str, float]] = []
    for line in path.read_text().splitlines():
        parts = line.strip().split()
        if len(parts) >= 2 and re.fullmatch(r"[0-9a-fA-F]{16}", parts[0]):
            v = float(parts[1])
            if 0.0 <= v <= 1.0001:
                rows.append((parts[0].lower(), v * 100.0))
    if len(rows) < 18:
        raise ValueError(f"Expected 18 hex-board probe lines in {path}, found {len(rows)}")
    return rows[:18]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("probes_file", type=Path)
    args = ap.parse_args()

    rows = parse_probes(args.probes_file)
    vals = [v for _, v in rows]
    grid = vals[:12]
    miles = vals[12:18]

    print("=== 625.95B COMPLETE 3x4 FREE-1K EXACT 12-CELL SPATIAL HEATMAP (S = 31,746) ===")
    for r in range(3):
        s = " | ".join(f"({r+1},{c}) {grid[r*4+c]:6.2f}%" for c in range(4))
        print(f"  Row {r+1}: {s}  | row mean = {sum(grid[r*4:r*4+4])/4:6.2f}%")

    best_i = max(range(12), key=lambda i: grid[i])
    worst_i = min(range(12), key=lambda i: grid[i])
    print(f"  Best 1024 cell : {NAMES[best_i]} = {grid[best_i]:.3f}%")
    print(f"  Worst 1024 cell: {NAMES[worst_i]} = {grid[worst_i]:.3f}% (spread = {grid[best_i]-grid[worst_i]:.2f} pp)")
    print(f"  DPDF-5(1,0) vs Snake-5(1,3): {grid[0]:.3f}% vs {grid[3]:.3f}% (delta = {grid[0]-grid[3]:+.3f} pp)")
    emp_w = (226 * grid[0] + 1 * grid[3]) / 227.0
    print(f"  256-Game Empirical Arrival-Weighted Exact P(32K | 31,744): {emp_w:.3f}%")

    print("\n=== MILESTONE JUMP vs DYNAMIC G=8 (47.32B) & DYNAMIC G=9 (93.59B) ===")
    for i, nm in enumerate(NAMES[12:18]):
        v10 = miles[i]
        v9 = PRIOR_G9[nm]
        v8 = PRIOR_G8[nm]
        d9 = f"{v10 - v9:+6.2f} pp" if v9 is not None else "   N/A   "
        d8 = f"{v10 - v8:+6.2f} pp" if v8 is not None else "   N/A   "
        v8s = f"{v8:6.2f}%" if v8 is not None else "   --  "
        print(f"  {nm:14s}: G=8={v8s} | G=9={v9:6.2f}% | Complete 3x4={v10:6.2f}% | vs G=9: {d9} | vs G=8: {d8}")


if __name__ == "__main__":
    main()

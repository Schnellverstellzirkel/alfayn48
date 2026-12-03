#!/usr/bin/env python3
"""Parse train_gpu live CSV lines (from a .csv or live_tail.txt) and summarize convergence."""
import csv
import sys


def parse(path: str):
    rows = []
    with open(path, "r", errors="replace") as f:
        for line in f:
            parts = [p.strip() for p in line.strip().split(",")]
            if len(parts) >= 13 and parts[0].isdigit() and parts[1].isdigit():
                sec = int(parts[0])
                moves = int(parts[1])
                mmps = float(parts[9])
                restarted = int(parts[10])
                r32 = int(parts[11])
                r_made = int(parts[12])
                rows.append((sec, moves, mmps, restarted, r32, r_made))
    if not rows:
        print(f"No train_gpu CSV lines found in {path}")
        return
    print(f"Parsed {len(rows)} train_gpu stat windows from {path}:")
    for sec, moves, mmps, rest, r32, r_made in rows[-12:]:
        rate = 100.0 * r32 / max(1, rest)
        print(f"  t={sec:4d}s | moves={moves/1e9:5.2f}B | {mmps:6.2f}M mv/s | 1-ply P(32K|16K)={rate:5.2f}% ({r32:,}/{rest:,})")
    last5 = rows[-5:]
    avg_rate = 100.0 * sum(r[4] for r in last5) / max(1, sum(r[3] for r in last5))
    avg_mps = sum(r[2] for r in last5) / len(last5)
    print(f"  --> Last-{len(last5)} window mean: {avg_rate:.2f}% raw 1-ply 16K->32K @ {avg_mps:.2f}M moves/s")


if __name__ == "__main__":
    for p in sys.argv[1:]:
        parse(p)

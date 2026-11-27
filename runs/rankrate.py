#!/usr/bin/env python3
# Read a trainer log of a rank run (runs/rank.sh): per window, the moves, the live conversion of restarted games and the
# share of moves where the 2-ply move differs from the 1-ply move (last column over moves).
# Usage: rankrate.py LOG WINDOW_SECONDS [SKIP_SECONDS]
import sys, math
log, w = sys.argv[1], float(sys.argv[2]); skip = float(sys.argv[3]) if len(sys.argv) > 3 else 0
rows = []
for l in open(log):
    p = l.strip().split(',')
    if len(p) >= 15:
        try: rows.append([float(x) for x in (p + ['0', '0', '0', '0'])[:19]])
        except ValueError: pass
prev = 0.0; out = {}
for r in rows:
    dm = r[1] - prev; prev = r[1]
    if r[0] < skip: continue
    k = int((r[0] - skip) // w)
    o = out.setdefault(k, [0.0] * 8)
    o[0] += dm; o[1] += r[12]; o[2] += r[13]; o[3] += r[14]; o[4] += r[15]; o[5] += r[16]; o[6] += r[17]; o[7] += r[18]
for k in sorted(out):
    m, made, died, dis, gs, as_, nt, act = out[k]; n = made + died; p = made / n if n else 0.0
    print("%6.0f-%6.0f s | %7.1f M moves | made %6d died %6d | rate %5.2f%% +- %.2f | differ %5.2f%% | mean gap %6.0f adv %6.0f | adv > T %5.2f%% | 2-ply move played %5.2f%%" % (
        skip + k * w, skip + (k + 1) * w, m / 1e6, made, died, 100 * p, 100 * math.sqrt(p * (1 - p) / n) if n else 0, 100 * dis / m if m else 0,
        gs / dis if dis else 0, as_ / dis if dis else 0, 100 * nt / m if m else 0, 100 * act / m if m else 0))

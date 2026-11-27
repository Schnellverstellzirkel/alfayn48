#!/usr/bin/env python3
"""deaths.py TRACE [LIMIT]: lost games of a trace whose last board to move has a tile sum below LIMIT (default 31744).
Per band of the last tile sum: count, empty cells and layout on the boards K moves before the death."""
import sys, numpy as np, collections
sys.path.insert(0, '.')
from tr import *
w, st, en = load(sys.argv[1]); LIMIT = int(sys.argv[2]) if len(sys.argv) > 2 else 31744
S, E, M = fields(w)
n = len(st); print('%d games, %d boards' % (n, len(w) - n))
BANDS = [(0, 2048), (2048, 4096), (4096, 8192), (8192, 16384), (16384, 24576), (24576, 28672), (28672, 30720), (30720, 31744)]
CROSS = [2048, 4096, 8192, 16384, 24576, 28672, 30720, 31744]
dead = [(a, b) for a, b in zip(st, en) if b > a and M[b - 1] < 15 and S[b - 1] < LIMIT]
# the last recorded board is the last board with a legal move: a 32768 game ends with max 15 only after the move, so use the tile sum
dead = [(a, b) for a, b in dead if S[b - 1] < LIMIT]
print('games whose last board to move is below %d: %d (%.2f%%)' % (LIMIT, len(dead), 100 * len(dead) / n))
base_e = collections.Counter(); base_row = [0, 0]
idx = np.random.default_rng(1).choice(len(w), 200000)
for i in idx:
    if w[i] == 0 or S[i] < 8192 or S[i] >= LIMIT: continue
    base_e[int(E[i])] += 1; base_row[0] += 1; base_row[1] += row_ok(w[i])
tot = sum(base_e.values())
print('all boards with tile sum 8192 to %d: empty cells 0: %.1f%% 1: %.1f%% 2: %.1f%% 3: %.1f%% 4+: %.1f%% | mean %.2f | four largest tiles on an edge line in order: %.1f%%' % (LIMIT,
    *[100 * base_e[k] / tot for k in range(4)], 100 * sum(v for k, v in base_e.items() if k >= 4) / tot, sum(k * v for k, v in base_e.items()) / tot, 100 * base_row[1] / base_row[0]))
for lo, hi in BANDS:
    d = [(a, b) for a, b in dead if lo <= S[b - 1] < hi]
    if not d: continue
    print('--- last tile sum %d to %d: %d deaths (%.2f%% of the games)' % (lo, hi, len(d), 100 * len(d) / n))
    # distance to the next crossing above, and overdue (sum past a crossing whose tile is missing)
    near = collections.Counter()
    for a, b in d:
        s = int(S[b - 1]); c = cells(w[b - 1])
        nxt = min(x for x in CROSS + [32768] if x > s); prv = max([x for x in CROSS if x <= s], default=0)
        # binary digits of s that are 1024 or more and not on the board as a tile = the board is late on a merge
        need = [k for k in range(10, 15) if (s >> k) & 1]; late = [k for k in need if k not in c]
        near['late on a tile of 1024+ (digits of the sum not on the board)' if late else 'tiles of 1024+ match the sum'] += 1
        near['within 512 above a crossing' if s - prv < 512 and prv > 0 else ('within 512 below a crossing' if nxt - s <= 512 else 'elsewhere')] += 1
    print('   ' + ' | '.join('%s: %d' % kv for kv in near.most_common()))
    for K in (1, 4, 8, 16, 32, 64, 128, 256):
        es = [int(E[b - K]) for a, b in d if b - K >= a]; rk = [row_ok(w[b - K]) for a, b in d if b - K >= a]; ck = [corner_ok(w[b - K]) for a, b in d if b - K >= a]
        if es: print('   %3d moves before the last move: mean empty cells %.2f, 2 or fewer %.0f%% | four largest on an edge line in order %.0f%% | largest in a corner %.0f%%' % (K, np.mean(es), 100 * np.mean([e <= 2 for e in es]), 100 * np.mean(rk), 100 * np.mean(ck)))

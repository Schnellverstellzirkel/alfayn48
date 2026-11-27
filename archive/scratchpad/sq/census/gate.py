#!/usr/bin/env python3
# gate.py GATES TABLE PROBE_OUT: tech A's gate boards (sq_gate_boards.txt) for one table against a blkud --probe text output
# (board, value, L R U D on the turned board, turn). Move values are mapped back to real moves by simulation; a board passes if
# some safe move is valued above the played one.
import sys
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(v << (4 * i) for i, v in enumerate(c))
def fsym(b, k):
    c = cells(b); o = [0] * 16
    for i in range(16):
        r, q = divmod(i, 4)
        if k & 4: r, q = q, r
        if k & 1: q = 3 - q
        if k & 2: r = 3 - r
        o[4 * r + q] = c[i]
    return pack(o)
def slide(row):
    t = [x for x in row if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(b, d):  # 0 L (toward column 0), 1 R, 2 U (toward row 0), 3 D
    c = cells(b); o = [0] * 16
    for k in range(4):
        idx = [4 * k + j for j in range(4)] if d < 2 else [4 * j + k for j in range(4)]
        if d in (1, 3): idx = idx[::-1]
        for i, v in zip(idx, slide([c[i] for i in idx])): o[i] = v
    return pack(o)
N = 'LRUD'
G = [l.split() for l in open(sys.argv[1]) if not l.startswith('#') and l.split()[3] == sys.argv[2]]
P = {}
for l in open(sys.argv[3]):
    p = l.split(); P[int(p[0], 16)] = ([float(x) for x in p[2:6]], int(p[6]))
ok = 0
for g in G:
    b = int(g[0], 16)
    if b not in P: print(f"{g[1]} {g[0]}: not in the table"); continue
    q, t = P[b]; tb = fsym(b, t); real = {}
    for d in range(4):
        if q[d] < 0: continue
        y = mv(tb, d)
        for e in range(4):
            if mv(b, e) != b and fsym(mv(b, e), t) == y: real[N[e]] = q[d]
    pl = real.get(g[4], -1.0); best_safe = max((real.get(m, -1.0) for m in g[5]), default=-1.0); pas = best_safe > pl; ok += pas
    print(f"{g[1]} {g[2]}: " + " ".join(f"{m} {real[m]:.4f}" for m in N if m in real) + f" | played {g[4]} {pl:.4f}, safe {g[5]} best {best_safe:.4f} -> {'pass' if pas else 'FAIL'}")
print(f"gate {sys.argv[2]}: a safe move valued above the played one on {ok} of {len(G)} boards")

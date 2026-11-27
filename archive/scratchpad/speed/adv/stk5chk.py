# stk5chk.py DIR CTL_TR CTL_OUT TABLES (architecture agent 2026-11-26 18:25): byte check of a stack conf's first chunk from empty. DIR holds
# arm.out, arm.src (--srclog of every move) and arm.tr (--trace --tracex) of games 0 .. N-1; the control is the cached live trace. Every game
# that leaves the control must leave it at a move whose srclog source is a stack part: code 12 (ENVUM veto), 13 or 14 (dvwin), code 1 with
# table 7 (free12 store), table 1 with codes 1 to 3 (uni8q answered by u8m_CD), or a table listed in TABLES (comma list of swapped masks).
import sys, collections, numpy as np
D, ctr, cout, tabs = sys.argv[1], sys.argv[2], sys.argv[3], {int(x) for x in sys.argv[4].split(",") if x}
A = open(D + "/arm.out").read().splitlines(); n = len(A); C = open(cout).read().splitlines()[:n]
t = np.fromfile(ctr, dtype="<u8"); z = np.flatnonzero(t == 0)[:n]; st = np.concatenate([[0], z[:-1] + 1])
src = collections.defaultdict(list)
for l in open(D + "/arm.src"):
    p = l.split(); src[int(p[0])].append((int(p[1]), int(p[2], 16), int(p[3], 16), int(p[4]), int(p[5])))
# 20:58 (coordinator 20:55): a u8m_CD miss is a stack part too. G2048_MSMISS=1 prints "msplay TABLE GAME MOVE SUM BOARD MASK INSET" after each
# move where the store does not hold the board and uni8q would advise. A game whose first divergence is at such a move of table 1, on the same
# board, is classed "u8m_CD miss". The lines are read from DIR/run.txt, DIR/arm.log (player.sh puts luck's stdout there) and from the files in STK5MISS (colon list, a replay of the same games).
import os
miss = {}
for f in [D + "/run.txt", D + "/arm.log"] + [x for x in os.environ.get("STK5MISS", "").split(":") if x]:
    for l in open(f) if os.path.exists(f) else []:
        q = l.split()
        if len(q) == 8 and q[0] == "msplay" and q[1] == "1": miss[(int(q[2]), int(q[3]))] = (int(q[5], 16), int(q[4]), int(q[7]))
missat = []
def part(c, u):
    if c == 12: return "ENVUM veto"
    if c in (13, 14): return "dvwin"
    if u == 7 and c == 1: return "free12 store"
    if u == 1 and c in (1, 2, 3): return "u8m_CD (table 1)"
    if u in tabs and c in (1, 2, 3): return f"swapped table {u}"
    return None
tally = collections.Counter(); bad = []; same = 0; outc = collections.Counter()
for g in range(n):
    S = sorted(src[g]); cg = t[st[g]:z[g]]; cx = cg[1::2]
    k = next((i for i, (m, b, x, c, u) in enumerate(S) if i >= len(cx) or x != cx[i]), None)
    if k is None and len(S) == len(cx): same += 1; assert A[g].split()[:4] == C[g].split()[:4], g; continue
    if k is None: bad.append((g, "trace lengths differ")); continue
    m, b, x, c, u = S[k]; p = part(c, u)
    if p is None and miss.get((g, m), (None,))[0] == b: p = "u8m_CD miss"; missat.append((g, m, miss[(g, m)][1], miss[(g, m)][2]))
    if p is None: bad.append((g, f"move {m} board {b:016x}: code {c} table {u}")); continue
    tally[p] += 1
    if A[g].split()[0] != C[g].split()[0]: outc[(p, "gained" if A[g].split()[0] == "1" else "lost")] += 1
print(f"stk5chk: {n} games: {same} equal the control, {sum(tally.values())} leave it at a stack part ({', '.join(f'{k} {v}' for k, v in tally.most_common())}), {len(bad)} otherwise")
for x in bad[:10]: print("stk5chk: BAD", x)
for x in missat: print(f"stk5chk: u8m_CD miss game {x[0]} move {x[1]} tile sum {x[2]} played move in uni8q's set {x[3]}")
if outc: print("stk5chk: changed outcomes by first source: " + ", ".join(f"{k[0]} {k[1]} {v}" for k, v in sorted(outc.items())))

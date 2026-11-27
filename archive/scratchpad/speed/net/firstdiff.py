"""firstdiff.py BASE.src ARM.src (architecture agent, 2026-11-23): per game, the first move number where the arm's afterstate differs from the
base's (srclog lines: game, move, board, afterstate, layer, table index ...), counted by the arm's layer and the base's layer there."""
import sys, collections
NAMES = {0: "search", 1: "table forced", 2: "table changed", 3: "table kept", 4: "relabelled table", 5: "frame", 6: "envelope", 7: "other"}
def load(p):
    g = collections.defaultdict(dict)
    for l in open(p):
        f = l.split()
        if len(f) < 5: continue
        g[int(f[0])][int(f[1])] = (f[3], int(f[4]))
    return g
b, a = load(sys.argv[1]), load(sys.argv[2]); c = collections.Counter(); same = 0
for gm, am in a.items():
    bm = b.get(gm, {}); d = next((m for m in sorted(am) if m in bm and am[m][0] != bm[m][0]), None)
    if d is None: same += 1; continue
    c[(NAMES.get(am[d][1], am[d][1]), NAMES.get(bm[d][1], bm[d][1]))] += 1
n = sum(c.values()); print(f"  first difference: {n} of {len(a)} games leave the base ({same} never do); by arm layer / base layer:")
for (x, y), k in c.most_common(): print(f"    {x} / {y}: {k} ({100 * k / max(n, 1):.1f}%)")

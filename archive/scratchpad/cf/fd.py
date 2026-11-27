# cf/fd.py (networks agent 2026-11-23): first differences of an arm against its base.
# usage: fd.py BASE.tr BASE.out ARM.tr ARM.out ARM.src
# Walks each game's (board, afterstate) pairs in both traces, finds the first move where the afterstates differ,
# and names the layer that chose the arm's move there (srclog code). Also counts wins of both sides in differing games.
import sys, struct, collections
def games(f):
    d = open(f, 'rb').read(); v = struct.unpack('<%dQ' % (len(d) // 8), d); gs, cur = [], []
    for x in v:
        if x == 0: gs.append(cur); cur = []
        else: cur.append(x)
    return gs
def won(f): return [int(l.split()[0]) for l in open(f)]
names = {0: 'search', 1: 'table one move', 2: 'table changed search', 3: 'table kept search', 4: 'relabelled table', 5: 'frame', 6: 'envelope', 7: 'other'}
bt, at = games(sys.argv[1]), games(sys.argv[3]); bw, aw = won(sys.argv[2]), won(sys.argv[4])
src = {}
for l in open(sys.argv[5]):
    p = l.split(); src[(int(p[0]), p[2], p[3])] = int(p[4])
n = min(len(bt), len(at), len(bw), len(aw)); cnt = collections.Counter(); wl = collections.Counter(); emp = collections.Counter(); same = 0
def ne(b): return sum(1 for i in range(16) if (b >> (4 * i)) & 15 == 0)
for g in range(n):
    b, a = bt[g], at[g]; k = None
    for i in range(0, min(len(b), len(a)) - 1, 2):
        if b[i] != a[i]: k = ('board', i); break
        if b[i + 1] != a[i + 1]: k = ('move', i); break
    if k is None and len(b) == len(a): same += 1; continue
    if k is None: cnt['length only'] += 1; continue
    if k[0] == 'board': cnt['board differs first (spawn)'] += 1; continue
    i = k[1]; c = src.get((g, '%016x' % a[i], '%016x' % a[i + 1]), -1)
    nm = names.get(c, 'not in srclog'); cnt[nm] += 1; emp[(nm, ne(a[i]))] += 1; wl[(nm, bw[g], aw[g])] += 1
print('%d games, %d play the same, %d differ' % (n, same, n - same))
for k, v in cnt.most_common(): print('  first difference by %s: %d' % (k, v))
for k, v in sorted(wl.items()): print('  %s: base won %d, arm won %d: %d games' % k + ('',) if False else '  %s: base %d arm %d: %d' % (k[0], k[1], k[2], v))
for k, v in sorted(emp.items()): print('  %s with %d empty cells: %d' % (k[0], k[1], v))

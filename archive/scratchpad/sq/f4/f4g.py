# f4g.py (Lean 2026-11-27): the other moves at certain-death decisions, by board logic. For each other legal move valued exactly 0 by
# sqX: is its afterstate dead on every spawn (one hole, no equal neighbours, neither a 2 nor a 4 beside the hole), dead on the 2 only
# (so 90% dead at once), or neither? Also what the move does: which rows or columns it shifts, whether a tile of 256 or more moves.
import numpy as np, collections, pickle, sys
sys.argv = [sys.argv[0], 'x']; L = '/mnt/steamlibrary/g2048math/lean_sq'
src = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/f4/f4f.py').read()
exec(src[src.index('def nibs'):src.index('V = {}')])
rows = pickle.load(open(f'{L}/f4_path.pkl', 'rb')); K = [(r[0], r[1], r[2], r[3]) for r in rows if r[4] == 1]
V = {}
for l in open(f'{L}/sqX_xv_probe.txt'):
    p = l.split(); v = float(p[1])
    if v == v: V[int(p[0], 16)] = (v, [float(p[2]), float(p[3]), float(p[4]), float(p[5])], int(p[6]))
def nb(i):
    r, k = divmod(i, 4); v = []
    if r > 0: v.append(i - 4)
    if r < 3: v.append(i + 4)
    if k > 0: v.append(i - 1)
    if k < 3: v.append(i + 1)
    return v
NB = [nb(i) for i in range(16)]
def merges(c): return sum(1 for i in range(16) for j in NB[i] if j > i and c[i] and c[i] == c[j])
def cls(y):
    c = nibs(y); em = [j for j in range(16) if c[j] == 0]
    if merges(c): return 'has a merge'
    if len(em) == 1:
        j = em[0]; t2 = any(c[i] == 1 for i in NB[j]); t4 = any(c[i] == 2 for i in NB[j])
        return 'one hole: dead on both' if not t2 and not t4 else 'one hole: dead on the 2 (90%)' if not t2 else 'one hole: dead on the 4 (10%)' if not t4 else 'one hole: both merge'
    return f'{len(em)} holes, no merge'
def show(x): c = nibs(x); return ' / '.join(' '.join(f"{(1 << c[4 * r + k]) if c[4 * r + k] else 0:5d}" for k in range(4)) for r in range(4))
T = collections.defaultdict(collections.Counter); big = collections.Counter(); ex = collections.defaultdict(list); seen = set()
for (g, k, x, b) in K:
    if b not in V or b in seen: continue
    seen.add(b); v, mvv, turn = V[b]; tb = fsym(b, turn); tx = fsym(x, turn)
    for d in range(4):
        y = mv(tb, d)
        if y == tb or y == tx: continue
        val = mvv[d]; band = '0' if val == 0 else 'under 0.3' if val < 0.3 else '0.3 to 0.7' if val < 0.7 else '0.7 and more'
        cb, cy = nibs(tb), nibs(y); moved = any(cb[i] >= 8 and cy[i] != cb[i] for i in range(16)); c = cls(y)
        T[band][c] += 1; big[(band, moved)] += 1
        if len(ex[(band, c)]) < 2: ex[(band, c)].append((tb, tx, y, val, v))
print(len(seen), "distinct boards before a certain-death move; their other legal moves by sqX's value and by the afterstate's board logic:")
for band in ('0', 'under 0.3', '0.3 to 0.7', '0.7 and more'):
    n = sum(T[band].values()); print(f"  value {band}: {n} moves; a tile of 256 or more moves in {big[(band, True)]}; " + ", ".join(f"{c}: {q}" for c, q in T[band].most_common()))
for key in sorted(ex):
    if key[0] != '0': continue
    for (tb, tx, y, val, v) in ex[key][:2]: print(f"  ex [{key[1]}] board {show(tb)}\n       played -> {show(tx)}\n       other  -> {show(y)}")

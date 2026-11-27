# techniques agent D: inside the one formation, where the next tile is built and how much room is left.
# Checkpoint boards: first board of each game with tile sum >= S, S every 256 from 24576 to 32640.
# Canonical frame: largest tile in cell 0, the frame (of the 2 that allow it) whose row 0 reads largest.
import sys, numpy as np, collections
sys.path.insert(0, sys.path[0]); from boards import Boards
B = Boards(sys.argv[1]); L = np.load(sys.path[0] + '/lab.npz'); win = L['win']; G = L['G'].astype(np.int64); n = len(win)
S = L['sum'].astype(np.int64); S[L['mx'] == 15] += 65536
starts = np.searchsorted(G, np.arange(n)); ends = np.searchsorted(G, np.arange(n), 'right')
def perm(o):
    P = []
    for i in range(16):
        r, k = divmod(i, 4)
        if o & 4: r, k = k, r
        if o & 2: r = 3 - r
        if o & 1: k = 3 - k
        P.append(r * 4 + k)
    return P
PS = [perm(o) for o in range(8)]
def canon(c):
    m = max(c); best = None
    for P in PS:
        cc = [c[P[i]] for i in range(16)]
        if cc[0] == m and (best is None or cc > best): best = cc
    return best
def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
def feats(b):
    c = [(b >> (4 * i)) & 15 for i in range(16)]; cc = canon(c)
    if cc is None: return None
    L = 1
    while L < 4 and cc[L] and cc[L] < cc[L - 1]: L += 1
    if L < 4: return dict(ok=False, empty=c.count(0))
    loose = [(cc[i], i) for i in range(4, 16) if cc[i]]
    loose.sort(reverse=True)
    v1, p1 = loose[0] if loose else (0, -1)
    v2, p2 = loose[1] if len(loose) > 1 else (0, -1)
    tail = cc[3]
    return dict(ok=True, empty=c.count(0), cell=p1, gap=tail - v1, pair=(v2 == v1 - 1 and p2 in nb(p1)) or (v2 == v1 and p2 in nb(p1)),
                twin=v2 == v1, row1=sum(1 for i in range(4, 8) if cc[i]), deep=sum(1 for i in range(8, 16) if cc[i] >= 5))
CPS = list(range(24576, 32641, 256))
rows = []
for g in range(n):
    a, b = starts[g], ends[g]; s = S[a:b]
    for cp in CPS:
        k = np.argmax(s >= cp)
        if s[k] < cp: break
        rows.append((g, cp, a + k))
idx = np.array([r[2] for r in rows]); bs = B[idx]
F = [feats(int(x)) for x in bs]
np.save(sys.path[0] + '/build_rows.npy', np.array(rows))
import pickle; pickle.dump(F, open(sys.path[0] + '/build_feats.pkl', 'wb'))
gw = win[np.array([r[0] for r in rows])]; cp = np.array([r[1] for r in rows])
def tab(name, key, bands):
    print(f"\n{name}")
    for lo, hi in bands:
        sel = [i for i in range(len(rows)) if lo <= cp[i] < hi and F[i] and F[i]['ok']]
        c = collections.defaultdict(list)
        for i in sel: c[key(F[i])].append(gw[i])
        tot = np.mean([gw[i] for i in sel])
        print(f"  checkpoints {lo}-{hi}: {len(sel)} boards (games counted once per checkpoint), win {100*tot:.1f}%")
        for k in sorted(c, key=lambda k: -len(c[k]))[:8]:
            v = np.array(c[k]); p = v.mean()
            print(f"     {str(k):>18}: {len(v):5d} ({100*len(v)/len(sel):5.1f}%) win {100*p:5.1f} +- {100*np.sqrt(p*(1-p)/len(v)):4.1f}")
BANDS = [(24576, 28672), (28672, 30720), (30720, 31744), (31744, 32256), (32256, 32641)]
tab("cell of the largest loose tile (canonical: row 0 = 16384 8192 4096 tail, cells 4-7 the row under it, 4 under the 16384)", lambda f: f['cell'], BANDS)
tab("empty cells", lambda f: min(f['empty'], 6), BANDS)
tab("ranks between the tail and the largest loose tile (0 = equal to the tail)", lambda f: min(f['gap'], 6), BANDS)
tab("largest loose tile has its helper (one rank lower or equal) next to it", lambda f: f['pair'], BANDS)
tab("tiles of 32+ below the second row", lambda f: min(f['deep'], 4), BANDS)

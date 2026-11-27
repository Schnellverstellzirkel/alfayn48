# survival curve of the losing games: V(k) = share of 4 replays passing +1024, k moves before death; source of the first move
import numpy as np, collections
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/late/'
R = 4; rows = np.load(D + 'cp.npy'); K = [1, 2, 4, 8, 16, 32, 64, 128, 256]
import os
w = np.loadtxt(D + 'cpA.out', usecols=0)
if os.path.exists(D + 'cpB.out'): w = np.r_[w, np.loadtxt(D + 'cpB.out', usecols=0)]
V = w.reshape(-1, R).mean(1); rows = rows[:len(V)]
src = {}
for h, off in [(h, o) for h, o in (('A', 0), ('B', 5400)) if os.path.exists(D + 'cp%s.src' % h)]:
    for l in open(D + 'cp%s.src' % h):
        g, m, b, a, c, li = l.split()
        if m == '0': src[(int(g) + off) // R] = src.get((int(g) + off) // R, []) + [int(c)]
NAMES = {0: 'search', 1: 'table, one allowed move', 2: 'table changed the search', 3: 'table kept the search', 4: 'relabelled table', 5: 'frame', 6: 'envelope', 7: 'other'}
G = V.reshape(-1, len(K)); print('games', len(G))
for j, k in enumerate(K):
    v = G[:, j]; print(f"k={k:4d}: V {100*v.mean():5.1f}% | V=0 {100*(v==0).mean():5.1f}% | V>=0.75 {100*(v>=0.75).mean():5.1f}%")
# turn: the nearest-to-death checkpoint, scanning from far to near, after which V stays under 0.5
turn = []
for gv in G:
    t = None
    for j in range(len(K) - 1, -1, -1):
        if gv[j:].max() < 0.5 if False else gv[:j + 1].max() < 0.5: t = K[j]; break
    turn.append(t)
c = collections.Counter(turn); print('turn (largest k with V < 0.5 at every k up to it):', sorted(c.items(), key=lambda x: (x[0] is None, x[0] or 0)))
srcs = collections.Counter(); 
for j, k in enumerate(K):
    cc = collections.Counter(src[i * len(K) + j][0] for i in range(len(G)) if i * len(K) + j in src)
    print(f"k={k:4d} first-move source:", {NAMES[a]: b for a, b in sorted(cc.items())})

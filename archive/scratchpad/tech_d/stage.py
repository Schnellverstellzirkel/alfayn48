# techniques agent D: formation by stage and win rate (1,000 empty-board games of f94 rung 3, seed 3)
import sys, numpy as np, collections
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load(sys.argv[1])); win = L['win']; G = L['G'].astype(np.int64); n = len(win)
l4 = label4(L); l6 = label6(L, l4)
starts = np.searchsorted(G, np.arange(n)); ends = np.searchsorted(G, np.arange(n), 'right')
STAGES = [2048, 4096, 8192, 12288, 16384, 16640, 17408, 18432, 20480, 24576, 28672, 29696, 30720, 31744, 32256, 32640]
def entries(S):
    # index of the first board with tile sum >= S in each game, -1 if never
    idx = np.full(n, -1)
    ok = L['sum'] >= S
    for g in range(n):
        a, b = starts[g], ends[g]; j = np.argmax(ok[a:b])
        if ok[a + j]: idx[g] = a + j
    return idx
E = {S: entries(S) for S in STAGES}
np.savez(sys.argv[2], **{str(S): E[S] for S in STAGES})
print(f"{n} games, {win.sum()} won ({100*win.mean():.1f}%)")
for S in STAGES:
    e = E[S]; g = np.flatnonzero(e >= 0); w = win[g]; lab = l4[e[g]]; lab6 = l6[e[g]]
    print(f"\nstage tile sum {S}: {len(g)} games reach it, win {100*w.mean():.1f}%")
    for k in range(len(NAMES4)):
        s = lab == k
        if s.sum() >= 5: p = w[s].mean(); print(f"   {NAMES4[k]:>13} {s.sum():4d} ({100*s.mean():5.1f}%)  win {100*p:5.1f} +- {100*np.sqrt(p*(1-p)/s.sum()):4.1f}")
    for k in range(len(NAMES6) - 1):
        s = lab6 == k
        if s.sum() >= 5: p = w[s].mean(); print(f"      {NAMES6[k]:>13} {s.sum():4d} ({100*s.mean():5.1f}%)  win {100*p:5.1f} +- {100*np.sqrt(p*(1-p)/s.sum()):4.1f}")

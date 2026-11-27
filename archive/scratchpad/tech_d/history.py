# techniques agent D: formation history per game, window by window of tile sum
import sys, numpy as np, collections
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load(sys.argv[1])); win = L['win']; G = L['G'].astype(np.int64); n = len(win)
l4 = label4(L); l6 = label6(L, l4); S = L['sum']
starts = np.searchsorted(G, np.arange(n)); ends = np.searchsorted(G, np.arange(n), 'right')
W = [(4096, 8192), (8192, 16384), (16384, 20480), (20480, 24576), (24576, 28672), (28672, 30720), (30720, 31744), (31744, 32768)]
MINRUN = 16  # a formation counts as held when it lasts 16 boards or more
def runs(x):
    # (label, length) of the runs of equal labels
    if len(x) == 0: return []
    cut = np.flatnonzero(np.diff(x) != 0) + 1; b = np.concatenate(([0], cut)); e = np.concatenate((cut, [len(x)]))
    return list(zip(x[b], e - b))
for name, lab, NM in (("top 4", l4, NAMES4), ("top 6", l6, NAMES6)):
    print(f"\n=== formation of the {name} ===")
    for lo, hi in W:
        dom = []; share = []; sw = []; alive = []
        for g in range(n):
            a, b = starts[g], ends[g]; s = S[a:b]; sel = (s >= lo) & (s < hi)
            if sel.sum() < 32: continue
            x = lab[a:b][sel]
            c = np.bincount(x, minlength=len(NM)); d = int(c.argmax())
            dom.append(d); share.append(c[d] / len(x))
            held = [k for k, m in runs(x) if m >= MINRUN]
            # switches between held formations (a short excursion back to the same one is not a switch)
            hs = [k for i, k in enumerate(held) if i == 0 or k != held[i - 1]]
            sw.append(len(hs) - 1 if hs else 0); alive.append(g)
        dom = np.array(dom); share = np.array(share); sw = np.array(sw); w = win[np.array(alive)]
        print(f"tile sum {lo}-{hi}: {len(dom)} games; boards in the main formation {100*share.mean():.1f}%; switches between held formations per game {sw.mean():.2f} (0: {100*(sw==0).mean():.0f}%)")
        for k, cnt in collections.Counter(dom).most_common(6):
            s = dom == k; p = w[s].mean()
            print(f"   main {NM[k]:>13} {cnt:4d} ({100*cnt/len(dom):5.1f}%) share {100*share[s].mean():5.1f}%  switches {sw[s].mean():.2f}  win {100*p:5.1f} +- {100*np.sqrt(p*(1-p)/cnt):4.1f}")
        # switch count and win
        for lo2, hi2 in ((0, 0), (1, 2), (3, 6), (7, 10**6)):
            s = (sw >= lo2) & (sw <= hi2)
            if s.sum() >= 10: p = w[s].mean(); print(f"      switches {lo2}-{hi2 if hi2 < 10**6 else 'more'}: {s.sum():4d} games, win {100*p:5.1f} +- {100*np.sqrt(p*(1-p)/s.sum()):4.1f}")

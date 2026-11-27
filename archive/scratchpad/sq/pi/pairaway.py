# pairaway.py ARM (Lean 2026-11-27, coordinator's reading of (ii)): the paired run ARM (PI/ARM.tr/.out) against the control live0 on the
# same 11,333 boards, each game valued by its st11k terminal at the measured 32768 rates of all live-conf traces (away.py): a cascade at
# home (fits acde) 0.8196 +- 0.0017, away 0.4861 +- 0.0196, no 2048 made 0. A game that makes the 2048 with no cascade first is classed
# by where the 2048 lands (bcde). SE of the paired valued difference includes the error of the two rates. Then the class transitions
# and the order features of the arm's extra away cascades (boards where the control went home).
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'away.py')).read().split('def one(tr):')[0].split('from multiprocessing import Pool')[1])
PI = '/mnt/steamlibrary/g2048math/lean_pi'; PH, SH, PA, SA = 0.8196, 0.0017, 0.4861, 0.0196
def classes(nm):
    d = np.fromfile(f'{PI}/{nm}.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]; won = [l.startswith('1') for l in open(f'{PI}/{nm}.out')]; C, X = [], []
    for gi in range(len(z)):
        g = d[st[gi]:z[gi]]; n2 = len(g) // 2; b, x = g[0:2 * n2:2], g[1:2 * n2:2]; s, f = tiles(b); sx, fx = tiles(x); c, xb = None, 0
        for i in np.flatnonzero((s >= 28928) & (f & 14 == 14) & (f & 1 == 0)):
            xi = int(x[i])
            if fx[i] & 1: break
            if doubled(xi): c, xb = (1 if fits(xi, HD) else 2), xi; break
        if not won[gi]: c = 0
        elif c is None: c = 1 if fits(int(g[-1]), HW) else 2
        C.append(c); X.append(xb)
    return np.array(C), np.array(X, np.uint64)
arm = sys.argv[1]; ca, xa = classes(arm); cc, xc = classes('live0'); n = len(ca); val = np.array([0.0, PH, PA])
d = val[ca] - val[cc]; dH = (np.sum(ca == 1) - np.sum(cc == 1)) / n; dA = (np.sum(ca == 2) - np.sum(cc == 2)) / n
se = np.sqrt(d.var(ddof=1) / n + (dH * SH) ** 2 + (dA * SA) ** 2)
print(f"{arm} against live0, {n} boards: home {np.sum(ca == 1)} / {np.sum(cc == 1)}, away {np.sum(ca == 2)} / {np.sum(cc == 2)}, no 2048 {np.sum(ca == 0)} / {np.sum(cc == 0)}")
print(f"valued at the 32768 rates: arm {val[ca].mean():.5f}, control {val[cc].mean():.5f}, paired {100 * d.mean():+.3f} +- {100 * se:.3f} points (sampling {100 * d.std(ddof=1) / np.sqrt(n):.3f}, rates {100 * np.sqrt((dH * SH) ** 2 + (dA * SA) ** 2):.3f})")
names = ['death', 'home', 'away']
print("transitions control -> arm: " + ", ".join(f"{names[i]} -> {names[j]} {int(((cc == i) & (ca == j)).sum())}" for i in range(3) for j in range(3) if i != j and ((cc == i) & (ca == j)).any()))
m = (cc == 1) & (ca == 2) & (xa > 0)
if m.any():
    _, Fa = feat.feats(xa[m]); _, Fc = feat.feats(xc[m & (xc > 0)])
    print(f"the arm's extra away cascades ({int(m.sum())} boards where the control went home): non-monotone lines mean {Fa['breaks'].mean():.2f} (control's home cascades on the same boards {Fc['breaks'].mean():.2f}), 2+ lines {np.mean(Fa['breaks'] >= 2):.2f} against {np.mean(Fc['breaks'] >= 2):.2f}, largest tile in a corner {Fa['maxhome'].mean():.2f} against {Fc['maxhome'].mean():.2f}, empty {Fa['empty'].mean():.2f} against {Fc['empty'].mean():.2f}")
mc = (cc == 2) & (xc > 0)
if mc.any(): _, Fl = feat.feats(xc[mc]); print(f"the control's own away cascades ({int(mc.sum())}): non-monotone lines mean {Fl['breaks'].mean():.2f}, 2+ lines {np.mean(Fl['breaks'] >= 2):.2f}, corner {Fl['maxhome'].mean():.2f}, empty {Fl['empty'].mean():.2f}")

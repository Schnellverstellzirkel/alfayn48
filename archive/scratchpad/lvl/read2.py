# R by the band of the game's last played exit: W of exit-path games that left at band b, over W of in-list games (same stage tile)
import sys, numpy as np, collections
R = [l.split() for l in open(sys.argv[1])]; LO = {'st11k': 28928, 'st12i': 26880, 'st13c': 23552}
def rat(a, na, b, nb):
    if na == 0 or nb == 0 or b == 0: return float('nan'), float('nan')
    pa, pb = a / na, b / nb; r = pa / pb; return r, r * np.sqrt((1 - pa) / max(a, 1) + (1 - pb) / max(b, 1))
for name in ('st11k', 'st12i', 'st13c'):
    rr = [x for x in R if x[0] == name]; I = [x for x in rr if x[2] == '1']; Ex = [x for x in rr if x[2] == '0']
    wi = sum(int(x[5]) for x in I); st = collections.Counter((int(x[3]) - LO[name]) // 256 for x in rr)
    print(f'{name}: {len(rr)} games make the stage tile (stage sums by 256-band from {LO[name]}: {dict(sorted(st.items()))}) | in list {len(I)} W {wi / max(len(I), 1):.3f} | exit path {len(Ex)} W {sum(int(x[5]) for x in Ex) / max(len(Ex), 1):.3f} | pooled R {rat(sum(int(x[5]) for x in Ex), len(Ex), wi, len(I))[0]:.3f} +- {rat(sum(int(x[5]) for x in Ex), len(Ex), wi, len(I))[1]:.3f}')
    if name == 'st11k':
        for hv, hn in (('1', 'home'), ('0', 'away')):
            A = [x for x in rr if x[4] == hv]; Ih = [x for x in A if x[2] == '1']; Eh = [x for x in A if x[2] == '0']
            r, se = rat(sum(int(x[5]) for x in Eh), len(Eh), wi, len(I))
            print(f'   stage tile {hn}: in list {len(Ih)} W {sum(int(x[5]) for x in Ih) / max(len(Ih), 1):.3f} | exit path {len(Eh)} W {sum(int(x[5]) for x in Eh) / max(len(Eh), 1):.3f} | R against all in list {r:.3f} +- {se:.3f}')
    nb = [x for x in Ex if x[6] == '0']; print(f'   exit path without a played exit (never in the list in the window): {len(nb)} W {sum(int(x[5]) for x in nb) / max(len(nb), 1):.3f}')
    bands = sorted(set((int(x[6]) - LO[name]) // 256 for x in Ex if x[6] != '0')); ws = wr = 0
    for bb in bands:
        sel = [x for x in Ex if x[6] != '0' and (int(x[6]) - LO[name]) // 256 == bb]; we = sum(int(x[5]) for x in sel); r, se = rat(we, len(sel), wi, len(I))
        hs = f' | home {sum(1 for x in sel if x[4] == "1")} W {sum(int(x[5]) for x in sel if x[4] == "1") / max(sum(1 for x in sel if x[4] == "1"), 1):.3f}, away {sum(1 for x in sel if x[4] == "0")} W {sum(int(x[5]) for x in sel if x[4] == "0") / max(sum(1 for x in sel if x[4] == "0"), 1):.3f}' if name == 'st11k' else ''
        print(f'   last exit at {LO[name] + 256 * bb:5d}+: {len(sel):5d} games W {we / max(len(sel), 1):.3f} | R {r:.3f} +- {se:.3f}{hs}')
        ws += len(sel); wr += len(sel) * r
    print(f'   visit-weighted mean R over exit bands {wr / max(ws, 1):.3f}')

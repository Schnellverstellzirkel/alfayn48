import sys, numpy as np, collections
R = [l.split() for l in open(sys.argv[1])]; LO = {'st11k': 28928, 'st12i': 26880, 'st13c': 23552}
def rat(a, na, b, nb):
    if na == 0 or nb == 0 or b == 0: return float('nan'), float('nan')
    pa, pb = a / na, b / nb; r = pa / pb; se = r * np.sqrt((1 - pa) / max(a, 1) + (1 - pb) / max(b, 1)); return r, se
for name in ('st11k', 'st12i', 'st13c'):
    rr = [x for x in R if x[0] == name]; P = collections.Counter(x[2] for x in rr)
    print(f'{name}: {len(rr)} games make the stage after entering the window: in list {P["1"]}, exit {P["0"]}, advised not class 3 {P["2"]}')
    bands = sorted(set((int(x[3]) - LO[name]) // 256 for x in rr)); tot = [0, 0, 0, 0]; wsum = 0; wr = 0
    for bb in bands:
        sel = [x for x in rr if (int(x[3]) - LO[name]) // 256 == bb]
        I = [x for x in sel if x[2] == '1']; Ex = [x for x in sel if x[2] == '0']
        wi = sum(int(x[5]) for x in I); we = sum(int(x[5]) for x in Ex); r, se = rat(we, len(Ex), wi, len(I))
        extra = ''
        if name == 'st11k':
            for hv, hn in (('1', 'home'), ('0', 'away')):
                Eh = [x for x in Ex if x[4] == hv]; Ih = [x for x in I if x[4] == hv]
                rh, sh = rat(sum(int(x[5]) for x in Eh), len(Eh), wi, len(I))
                extra += f' | exit {hn} {len(Eh)} W {sum(int(x[5]) for x in Eh) / max(len(Eh), 1):.3f} R {rh:.2f} +- {sh:.2f} (in list {hn} {len(Ih)} W {sum(int(x[5]) for x in Ih) / max(len(Ih), 1):.3f})'
        print(f'  stage made at {LO[name] + 256 * bb:5d}+: in list {len(I):5d} W {wi / max(len(I), 1):.3f} | exit {len(Ex):5d} W {we / max(len(Ex), 1):.3f} | R {r:.2f} +- {se:.2f}{extra}')
        if len(Ex) and len(I) and wi: wsum += len(Ex); wr += len(Ex) * r
        tot[0] += wi; tot[1] += len(I); tot[2] += we; tot[3] += len(Ex)
    r, se = rat(tot[2], tot[3], tot[0], tot[1]); print(f'  all: in list W {tot[0] / max(tot[1], 1):.3f} ({tot[1]}), exit W {tot[2] / max(tot[3], 1):.3f} ({tot[3]}) | pooled R {r:.2f} +- {se:.2f} | exit-weighted mean of band R {wr / max(wsum, 1):.3f}')

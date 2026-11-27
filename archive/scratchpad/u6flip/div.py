# div.py (networks agent 2026-11-26): first divergence of the 138 uni6x sums1 flips (stack4u6 against stack4n, own26880 seed 1).
#   div.py prep: from rep/ARM_G.src (srclog: game move board after code table) find the first move where the afterstates differ;
#     write boards.txt (umadv input: the divergence board) and arm.tr/.out, ctl.tr/.out (archcal trace input: board, afterstate per move).
#   div.py read: join umadv sets (old.adv live uni6x, new.adv sums1 uni6x) and archcal classes (live and arm list) and print classes.
import sys, collections, pickle, numpy as np
sys.path.insert(0, '/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
exec(open('/mnt/steamlibrary/g2048math/techA/win16/deathgate.py').read().split("for f in")[0])
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/u6flip/'
CODE = {0:'search',1:'table',2:'table',3:'table',4:'relabelled',5:'frame',6:'envelope',7:'other',8:'shield',9:'umloose',10:'tiebreak',12:'envum',13:'deathveto',14:'deathvetoall',15:'s3veto'}
F = [tuple(map(int, l.split())) for l in open(D + 'flips.txt')]
def src(arm, g): return [(int(x[2], 16), int(x[3], 16), int(x[4]), int(x[5])) for x in (l.split() for l in open(f'{D}rep/{arm}_{g}.src')) if int(x[0]) == g]
def nempty(b): return sum(1 for i in range(16) if (b >> 4 * i) & 15 == 0)
if sys.argv[1] == 'prep':
    R = {}; bt = open(D + 'boards.txt', 'w'); tr = {'arm': [], 'ctl': []}; out = {'arm': [], 'ctl': []}
    for g, bw, aw in F:
        try: C = src('stack4n', g); A = src('stack4u6', g)
        except FileNotFoundError: R[g] = None; continue
        k = next((i for i in range(min(len(C), len(A))) if C[i][1] != A[i][1]), None)
        if k is None: R[g] = ('nodiv', len(C), len(A)); continue
        assert C[k][0] == A[k][0], g
        R[g] = (k, A[k][0], C[k][1], A[k][1], C[k], A[k], len(C), len(A))
        bt.write(f'{A[k][0]:016x} 1_{g} {k} {tsum(A[k][0])} {which(A[k][0], C[k][1])}\n')
        for arm, S in (('arm', A), ('ctl', C)):
            tr[arm].extend([S[k][0], S[k][1], 0]); out[arm].append(str(bw if arm == 'ctl' else aw))
    for arm in tr: np.array(tr[arm], dtype='<u8').tofile(D + arm + '.tr'); open(D + arm + '.out', 'w').write('\n'.join(out[arm]) + '\n')
    pickle.dump(R, open(D + 'div.pkl', 'wb')); print('prep:', sum(1 for r in R.values() if r and r[0] != 'nodiv'), 'divergences,', sum(1 for r in R.values() if r is None), 'missing,', sum(1 for r in R.values() if r and r[0] == 'nodiv'), 'no divergence')
else:
    R = pickle.load(open(D + 'div.pkl', 'rb'))
    ADV = {}
    for lo, ln in zip(open(D + 'old.adv'), open(D + 'new.adv')):
        a = lo.split(); b = ln.split(); assert a[:5] == b[:5]; ADV[int(a[1].split('_')[1])] = (a[6], a[7], a[12], b[6], b[7], b[12])
    dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
    CL = {}
    for arm in ('arm', 'ctl'):
        for lst in ('live', 'ss1'):
            try: r = np.fromfile(f'{D}{arm}_{lst}.rec', dtype=dt)
            except FileNotFoundError: continue
            for x in r: CL[(arm, lst, int(x['y']))] = int(x['c'])
    G = [g for g, bw, aw in F if R.get(g) and R[g][0] != 'nodiv']; order = {g: i for i, g in enumerate(G)}
    rows = []; EXTRA = {}
    for g, bw, aw in F:
        r = R.get(g)
        if not r or r[0] == 'nodiv': rows.append((g, aw > bw, 'nodiv' if r else 'missing')); continue
        k, b, xc, xa, Cm, Am, nc, na = r; o = ADV.get(g)
        O = set() if o is None or o[2] == '-' else set(o[2]); N = set() if o is None or o[5] == '-' else set(o[5])
        if not O and not N: cls = 'no uni6x advice'
        elif not O: cls = 'live none'
        elif not N: cls = 'arm none'
        elif N == O: cls = 'same set'
        elif N > O: cls = 'widened'
        elif N < O: cls = 'narrowed'
        elif not (N & O): cls = 'disjoint'
        else: cls = 'overlap'
        ca = CL.get(('arm', 'live', xa), CL.get(('arm', 'ss1', xa), -1)); cc = CL.get(('ctl', 'live', xc), CL.get(('ctl', 'ss1', xc), -1))
        A = src('stack4u6', g); Cc = src('stack4n', g)
        at3 = sum(1 for x in A[k:] if x[2] in (1, 2, 3) and x[3] == 3); ct3 = sum(1 for x in Cc[k:] if x[2] in (1, 2, 3) and x[3] == 3)
        aend = tsum(A[-1][1]); cend = tsum(Cc[-1][1]); EXTRA[g] = (at3, ct3, aend, cend)
        rows.append((g, aw > bw, cls, k, tsum(b), which(b, xc), which(b, xa), CODE.get(Am[2], str(Am[2])), Am[3], CODE.get(Cm[2], str(Cm[2])), ''.join(sorted(O)) or '-', ''.join(sorted(N)) or '-', o[0] + ':' + o[1] if o else '?', o[3] + ':' + o[4] if o else '?', ca, cc, na - k, nc - k, round(pdie(xc), 2), round(pdie(xa), 2), nempty(xc), nempty(xa), b))
    pickle.dump(rows, open(D + 'rows.pkl', 'wb'))
    C = collections.Counter((x[2], x[1]) for x in rows)
    for c in sorted(set(x[2] for x in rows)): print(f'{c:16s} gained {C[(c, True)]:3d} lost {C[(c, False)]:3d}')
    E = collections.Counter((x[14], x[1]) for x in rows if len(x) > 3)
    print('arm move class (0 in list, 1 list exit, 2 cap exit, 3 target, -1 not traced):', {f'{c} {"gained" if w else "lost"}': n for (c, w), n in sorted(E.items())})
    for w in (True, False):
        m = [x[16] for x in rows if len(x) > 3 and x[1] == w]; mc = [x[17] for x in rows if len(x) > 3 and x[1] == w]
        print(('gained' if w else 'lost  '), f'moves from divergence to the arm game end: median {np.median(m):.0f}, quartiles {np.percentile(m, 25):.0f} {np.percentile(m, 75):.0f}; control median {np.median(mc):.0f}; under 50 moves {sum(1 for v in m if v < 50)}')
    for x in rows:
        if len(x) <= 3: print(x); continue
        print(f'{x[2]:10s} game {x[0]:4d} {"gained" if x[1] else "lost  "} move {x[3]} sum {x[4]} ctl {x[5]} arm {x[6]} (arm {x[7]} t{x[8]}, ctl {x[9]}) | uni6x live {x[10]} ss1 {x[11]} | first live {x[12]} arm {x[13]} | class arm {x[14]} ctl {x[15]} | to end arm {x[16]} ctl {x[17]} | pdie ctl {x[18]} arm {x[19]} | empty ctl {x[20]} arm {x[21]} | {grid(x[22]).replace(chr(10), " / ")} | after: uni6x moves arm {EXTRA[x[0]][0]} ctl {EXTRA[x[0]][1]}, end sum arm {EXTRA[x[0]][2]} ctl {EXTRA[x[0]][3]}')

# after 31744: excess potential E = (tiles below 1024) - popcount(their sum); hazard by (popcount, E), ours against d8
import numpy as np, glob, collections
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
PC = np.array([bin(i).count('1') for i in range(4096)])
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    vis = collections.Counter(); dea = collections.Counter(); ng = nw = 0
    chk = collections.defaultdict(lambda: [0, 0])     # E at the first board with small sum >= 512 and >= 896: [games, wins]
    mxE = collections.defaultdict(lambda: [0, 0])     # largest E over the stage
    extra = [0, 0]; dE = collections.Counter(); dfree = collections.Counter()
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int8); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
            B = c[0::2] if s[0] == s[1] else c
            big = (B >= 10); ok = np.all([(B == k).any(1) for k in range(10, 15)], axis=0) & (B.max(1) < 15)
            i0 = np.flatnonzero(ok)
            if len(i0) == 0: continue
            won = (B.max() >= 15); j = i0[0]
            end = np.flatnonzero(B.max(1) >= 15); j1 = end[0] if len(end) else len(B)
            S = B[j:j1]; ng += 1; nw += won
            sm = np.where((S > 0) & (S < 10), 1 << np.clip(S, 0, 9).astype(np.int64), 0); ssum = sm.sum(1); nsm = ((S > 0) & (S < 10)).sum(1)
            nb = (S >= 10).sum(1); pc = PC[ssum]; E = nsm - pc
            for p, e, b in zip(pc, E, nb): vis[(p, min(e, 4), b > 5)] += 1
            if not won:
                dea[(pc[-1], min(E[-1], 4), nb[-1] > 5)] += 1; dE[E[-1]] += 1; extra[int(nb[-1] > 5)] += 1
            for thr in (512, 896):
                k = np.flatnonzero(ssum >= thr)
                if len(k): q = chk[(thr, min(E[k[0]], 3))]; q[0] += 1; q[1] += won
            q = mxE[min(E.max(), 5)]; q[0] += 1; q[1] += won
    print(f'{name}: {ng} games reach 31744 (all five big tiles), won {nw/ng*100:.1f}%, lost {ng-nw}')
    print('  dead boards: excess E', dict(sorted(dE.items())), ' extra big tile', extra[1], 'of', sum(extra))
    print('  hazard per 1,000 board visits by popcount of small sum (rows) and E (columns 0..4+), five big tiles only:')
    for p in range(11):
        row = []
        for e in range(5):
            v = vis[(p, e, False)]; dd = dea[(p, e, False)]
            row.append(f'{dd:4d}/{v:7d} {1000*dd/v:6.2f}' if v else ' ' * 19)
        print(f'   pc {p:2d} ' + ' | '.join(row))
    for thr in (512, 896):
        print(f'  win by E at the first board with small sum >= {thr}:', ', '.join(f'E={e}: {chk[(thr,e)][1]/chk[(thr,e)][0]*100:.1f}% of {chk[(thr,e)][0]}' for e in range(4) if chk[(thr, e)][0]))
    print('  win by the largest E over the stage:', ', '.join(f'{e}: {mxE[e][1]/mxE[e][0]*100:.1f}% of {mxE[e][0]}' for e in range(6) if mxE[e][0]))

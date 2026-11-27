# after 31744: how often the five big tiles leave their cells, and the win rate by that count (ours and d8)
import numpy as np, glob, collections
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    byk = collections.defaultdict(lambda: [0, 0]); tot = mv = 0; lastmove = collections.Counter(); nl = 0; t10 = [0]; by10 = collections.defaultdict(lambda: [0, 0])
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int8); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
            B = c[0::2] if s[0] == s[1] else c
            ok = np.all([(B == k).any(1) for k in range(10, 15)], axis=0) & (B.max(1) < 15)
            i0 = np.flatnonzero(ok)
            if len(i0) == 0: continue
            won = B.max() >= 15; end = np.flatnonzero(B.max(1) >= 15); j1 = end[0] if len(end) else len(B)
            S = B[i0[0]:j1]
            # position of each big tile k = 11..14 (unique); 10 can be doubled, so track 11..14 and the 10 next to them
            P = np.stack([np.argmax(S == k, 1) for k in range(11, 15)], 1)
            pres = np.all([(S == k).any(1) for k in range(11, 15)], axis=0); both = pres[1:] & pres[:-1]
            one10 = ((S == 10).sum(1) == 1); P10 = np.argmax(S == 10, 1); m10 = (one10[1:] & one10[:-1] & (P10[1:] != P10[:-1])); n10 = int(m10.sum()); t10[0] += n10; q10 = by10[min(n10, 3)]; q10[0] += 1; q10[1] += won
            moved = np.any(P[1:] != P[:-1], 1) & both; k = int(moved.sum()); tot += len(moved); mv += k
            q = byk[min(k, 4) if k < 5 else (5 if k < 20 else 6)]; q[0] += 1; q[1] += won
            if not won:
                nl += 1; mm = np.flatnonzero(moved); lastmove[(len(S) - 1 - mm[-1]) // 10 * 10 if len(mm) else -1] += 1
    print(f'{name}: {mv} of {tot} moves after 31744 shift a tile of 2048 to 16384 with all four present before and after ({100*mv/tot:.2f}%)')
    print('  win by the number of such moves in the game:', ', '.join(f'{["0","1","2","3","4","5-19","20+"][k]}: {byk[k][1]/byk[k][0]*100:.1f}% of {byk[k][0]}' for k in range(7) if byk[k][0]))
    print(f'  the lone 1024 changes cell on {t10[0]} moves; win by that count:', ', '.join(f'{k}: {by10[k][1]/by10[k][0]*100:.1f}% of {by10[k][0]}' for k in range(4) if by10[k][0]))
    print('  lost games, moves from the last shift to the death (tens):', dict(sorted(lastmove.items())[:12]))

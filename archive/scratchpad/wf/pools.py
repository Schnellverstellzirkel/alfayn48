# pools.py (networks agent 2026-11-27, whole-frame step 2): entry pools for the frame retention test. For macroxue d8 (all games) and
# ours (live conf a81d905e0877, first 1,000 games of empty_4000_1): the first board at tile sum 25600, 28672 and 30592 with one 16384 and
# no 32768. Files wf/pool_SRC_SUM.bin (u64 boards) and .txt "won lastsum square" per board (the source game's own result; square = the
# four largest tiles form a 2x2 block on that board).
import numpy as np, glob, sys
M = '/mnt/steamlibrary/g2048math'; D = sys.argv[1]; TH = [25600, 28672, 30592]; SH = [np.uint64(4 * i) for i in range(16)]
def square(b):
    c = [(b >> (4 * i)) & 15 for i in range(16)]; top = sorted(range(16), key=lambda i: -c[i])[:4]
    r = {x // 4 for x in top}; k = {x % 4 for x in top}
    return int(len(r) == 2 and len(k) == 2 and max(r) - min(r) == 1 and max(k) - min(k) == 1)
def run(src, files, cap):
    out = {t: [] for t in TH}; ng = 0
    for f in files:
        w = np.memmap(f, dtype='<u8', mode='r')
        if len(w) < 4: continue
        n = min(len(w), 40_000_000) if cap else len(w); w = np.array(w[:n]); z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1])
        for a, e in zip(s0, z):
            if cap and ng >= cap: break
            B = w[a:e:2]
            if len(B) < 50: continue
            ng += 1; nb = np.stack([((B >> s) & np.uint64(15)).astype(np.int64) for s in SH]); sm = np.where(nb > 0, np.int64(1) << nb, 0).sum(0)
            won = int((nb == 15).any()); last = int(sm[-1])
            for t in TH:
                k = int(np.searchsorted(sm, t))
                if k >= len(B): break
                b = int(B[k]); c = [(b >> (4 * i)) & 15 for i in range(16)]
                if c.count(14) != 1 or 15 in c: continue
                out[t].append((b, won, last, square(b)))
    for t in TH:
        np.array([x[0] for x in out[t]], dtype='<u8').tofile(f'{D}/pool_{src}_{t}.bin'); open(f'{D}/pool_{src}_{t}.txt', 'w').write(''.join(f'{x[1]} {x[2]} {x[3]}\n' for x in out[t]))
        o = out[t]; print(f'{src} {t}: {len(o)} boards from {ng} games, source win {100 * np.mean([x[1] for x in o]):.2f}%, square {100 * np.mean([x[3] for x in o]):.1f}%, source deaths in 30720-31743 {100 * np.mean([(not x[1]) and 30720 <= x[2] < 31744 for x in o]):.2f}%')
R = M + '/macroxue/run/'
run('d8', sorted(glob.glob(R + 'mx_d8_n*.bin') + glob.glob(R + 'mx_d8_q*.bin')), 0)
run('own', [M + '/traces/base/c_a81d905e0877_empty_4000_1.tr'], 1000)

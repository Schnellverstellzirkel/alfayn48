# one-merge full boards at the start of a visit, tile sum 30720 to 31743, 16384 on the board; ours and d8, up to 5000 each
import numpy as np, glob
rng = np.random.default_rng(9); sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def pairs(B):
    b = B.reshape(-1, 4, 4); return ((b[:, :, 1:] == b[:, :, :-1]) & (b[:, :, 1:] > 0)).sum((1, 2)) + ((b[:, 1:, :] == b[:, :-1, :]) & (b[:, 1:, :] > 0)).sum((1, 2))
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/'
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    V = []
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
            Bw = g[0::2] if s[0] == s[1] else g; B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s
            mx = B.max(1)
            if mx.max() < 14: continue
            won = mx.max() >= 15; e = (B == 0).sum(1); P = pairs(B)
            lg = np.ones(len(B), bool); lg[-1] = bool(won) or P[-1] > 0
            inF = (e == 0) & lg; stv = np.flatnonzero(inF & ~np.r_[False, inF[:-1]])
            for t in stv:
                if mx[t] == 14 and 30720 <= sb[t] < 31744 and P[t] == 1: V.append(int(Bw[t]))
    idx = rng.choice(len(V), size=min(5000, len(V)), replace=False)
    open(D + name + '.hex', 'w').write(''.join('%016x %016x\n' % (V[i], V[i]) for i in idx)); print(name, len(V), 'one-merge visit boards', len(idx), 'kept')

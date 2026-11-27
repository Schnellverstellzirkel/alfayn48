# full-board visits x hazard in the early bands, ours against d8; also samples first boards of visits (all, and one-merge) for exact danger
import numpy as np, glob, collections
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); rng = np.random.default_rng(11)
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/early/'
BN = ['8192: 8192 to 12287', '8192: 12288 to 16383', '16384: to 20479', '16384: 20480 to 24575', '16384: 24576 to 28671']
def band(mx, s):
    if mx == 13: return 0 if s < 12288 else 1
    if mx == 14: return 2 if s < 20480 else 3 if s < 24576 else 4 if s < 28672 else -1
    return -1
def pairs(B):
    b = B.reshape(-1, 4, 4); return ((b[:, :, 1:] == b[:, :, :-1]) & (b[:, :, 1:] > 0)).sum((1, 2)) + ((b[:, 1:, :] == b[:, :-1, :]) & (b[:, 1:, :] > 0)).sum((1, 2))
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    ng = np.zeros(5); vis = np.zeros(5); dv = np.zeros(5); dall = np.zeros(5); S = collections.defaultdict(list); S1 = collections.defaultdict(list)
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
            Bw = g[0::2] if s[0] == s[1] else g; B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s
            mx = B.max(1); won = mx.max() >= 15; e = (B == 0).sum(1); P = pairs(B)
            bd = np.array([band(m, x) for m, x in zip(mx, sb)])
            for k in set(bd.tolist()) - {-1}: ng[k] += 1
            lg = np.ones(len(B), bool); lg[-1] = bool(won) or P[-1] > 0
            inF = (e == 0) & lg; stv = np.flatnonzero(inF & ~np.r_[False, inF[:-1]])
            for t in stv:
                k = bd[t]
                if k < 0: continue
                vis[k] += 1; S[k].append(int(Bw[t]))
                if P[t] == 1: S1[k].append(int(Bw[t]))
            if not won:
                k = bd[-1]
                if k >= 0:
                    dall[k] += 1
                    if len(B) >= 2 and e[-2] == 0: dv[k] += 1     # the last board before the dead one was full: death from inside a visit
    print(name)
    for k in range(5):
        print(f"  {BN[k]:24s} games {int(ng[k])}: visits a game {vis[k]/ng[k]:6.1f}, deaths per 1000 visits {1000*dv[k]/max(vis[k],1):.2f}, loss of entering games {100*dall[k]/ng[k]:.2f}% ({int(dall[k])}, {int(dv[k])} from inside a visit)")
        for lab, L in (('all', S[k]), ('one', S1[k])):
            idx = rng.choice(len(L), size=min(2000, len(L)), replace=False)
            open(D + f'{name}_{k}_{lab}.hex', 'w').write(''.join('%016x %016x\n' % (L[i], L[i]) for i in idx))

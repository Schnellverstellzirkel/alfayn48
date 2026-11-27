# last boards before death in the early bands, against near-full boards of the same band: frame shapes
import numpy as np, glob, collections
v = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), v); frame = v['frame']; SY = v['SY']; SNAKE = v['SNAKE']
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); inv = np.argsort(SNAKE); rng = np.random.default_rng(2)
BN = ['8192: 8192 to 12287', '8192: 12288 to 16383', '16384: to 20479', '16384: 20480 to 24575', '16384: 24576 to 28671']
def band(mx, s):
    if mx == 13: return 0 if s < 12288 else 1
    if mx == 14: return 2 if s < 20480 else 3 if s < 24576 else 4 if s < 28672 else -1
    return -1
def shape(B):
    """per board: 'block' (top four distinct in a 2x2 corner), 'row' (top four along one edge from the corner), 'off' (max off corner), 'other'"""
    out = []
    for b in B:
        top = sorted(b.tolist(), reverse=True)[:4]; lab = 'other'
        if len(set(top)) == 4:
            for P in SY:
                q = b[P]
                if q[0] != b.max(): continue
                if sorted([q[0], q[1], q[4], q[5]], reverse=True) == top: lab = 'block'; break
                if sorted(q[:4].tolist(), reverse=True) == top and list(q[:4]) == top: lab = 'row'
        if lab == 'other' and not any(b[P][0] == b.max() for P in SY): lab = 'off'
        out.append(lab)
    return np.array(out)
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    last = collections.defaultdict(list); base = collections.defaultdict(list)
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int8); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
            B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s; mx = B.max(1)
            bd = np.array([band(m, x) for m, x in zip(mx, sb)]); e = (B == 0).sum(1)
            if mx.max() < 15 and bd[-1] >= 0: last[bd[-1]].append(B[-2].astype(np.int8).copy())
            nf = np.flatnonzero((e <= 1) & (bd >= 0))
            for t in nf[rng.random(len(nf)) < 0.02]: base[bd[t]].append(B[t].astype(np.int8).copy())
    print(name)
    for k in range(5):
        for lab, L in (('deaths', last[k]), ('near-full boards', base[k])):
            if not L: continue
            X = np.array(L); F = frame(X.astype(np.int16)); sp = collections.Counter(shape(X))
            n = len(X)
            print(f"  {BN[k]:22s} {lab:16s} {n:6d}: OFF {100*F['off'].mean():5.1f}%  CUT {100*F['cut'].mean():5.1f}%  shape " + ' '.join(f"{a} {100*b/n:.0f}%" for a, b in sp.most_common()))

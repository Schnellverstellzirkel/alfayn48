# frame at the 31744 entry (first board with tile sum >= 31744 and the 16384 on it), and the win rate by frame
import numpy as np, glob, collections, sys
v = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), v); frame = v['frame']; SY = v['SY']; SNAKE = v['SNAKE']
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); inv = np.argsort(SNAKE)
def cls(b):
    b = np.array(b); top = sorted(b.tolist(), reverse=True)[:5]
    F = frame(b[None].astype(np.int16)); O = F['O'][0][inv]
    if F['off'][0]: return 'max off corner'
    for P in SY:
        q = b[P]
        if q[0] == b.max() and sorted([q[0], q[1], q[4], q[5]], reverse=True) == top[:4] and len(set(top[:4])) == 4:
            return 'block 2x2' + (' + 1024 beside' if 10 in (q[2], q[8]) else '')
    if list(O[:5]) == [14, 13, 12, 11, 10]: return 'row 16384..1024'
    if list(O[:4]) == [14, 13, 12, 11]: return 'row 16384..2048, 1024 elsewhere'
    return 'other'
pats = {'ours': '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin', 'd8': '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin',
        'record on our 30720 boards': '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/rpl30t_*.out.trace'}
for name, pat in pats.items():
    C = collections.defaultdict(lambda: [0, 0, 0])
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 4: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
            B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s
            ix = np.flatnonzero((sb >= 31744) & (B.max(1) == 14))
            if len(ix) == 0: continue
            won = B.max() >= 15; k = cls(B[ix[0]]); C[k][0] += 1; C[k][1] += won
            # moves spent from 31744 to the end
            C[k][2] += len(B) - ix[0]
    n = sum(x[0] for x in C.values()); w = sum(x[1] for x in C.values())
    print(f"{name}: {n} games enter 31744, win {100*w/n:.1f}%")
    for k, x in sorted(C.items(), key=lambda t: -t[1][0]): print(f"    {k:34s} {100*x[0]/n:5.1f}% of entries, win {100*x[1]/x[0]:5.1f}% ({x[0]} games), moves to the end {x[2]/x[0]:.0f}")

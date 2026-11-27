# reconcile: deaths whose game ends in 28672 to 31743, CUT and OFF measured four ways
import numpy as np, glob, collections
v = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), v); frame = v['frame']
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
C = collections.Counter(); n = 0; ngames = 0; lost_all = 0
tsum = lambda b: int(np.where(b > 0, 1 << b.astype(np.int64), 0).sum())
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]; ngames += 1
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int16); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
        if c.max() >= 15 or s[0] != s[1]: continue
        lost_all += 1
        B = c[0::2]; A = c[1::2]
        fs = s[0::2][-1]
        lb = B[-2]; la = A[len(B) - 2] if len(A) >= len(B) - 1 else None    # last board to move, and its afterstate (the last afterstate)
        sa = tsum(la)
        inband_final = 28672 <= fs < 31744 and B[-1].max() == 14
        inband_after = 28672 <= sa < 31744 and la.max() == 14
        F = frame(np.array([lb, la], dtype=np.int16))
        for lab, inb in (('band by final board', inband_final), ('band by last afterstate', inband_after)):
            if not inb: continue
            C[(lab, 'n')] += 1
            C[(lab, 'board CUT or OFF')] += bool(F['cut'][0] or F['off'][0]); C[(lab, 'board CUT')] += bool(F['cut'][0])
            C[(lab, 'afterstate CUT or OFF')] += bool(F['cut'][1] or F['off'][1]); C[(lab, 'afterstate CUT')] += bool(F['cut'][1])
print(ngames, 'games,', lost_all, 'lost')
for lab in ('band by final board', 'band by last afterstate'):
    m = C[(lab, 'n')]; print(f"{lab}: {m} deaths ({100*m/ngames:.2f}% of games)")
    for k in ('board CUT or OFF', 'board CUT', 'afterstate CUT or OFF', 'afterstate CUT'):
        print(f"   {k:24s} {C[(lab, k)]:4d} = {100*C[(lab, k)]/m:.1f}% of these deaths, {100*C[(lab, k)]/lost_all:.1f}% of all deaths")

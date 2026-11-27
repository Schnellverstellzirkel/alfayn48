# lost games dying before 31744: are their last boards CUT or OFF (fixed frame)?
import numpy as np, glob, collections
ns = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), ns); frame = ns['frame']
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
BANDS = [20480, 28672, 30720, 31744]
R = collections.defaultdict(lambda: np.zeros(8))
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int16); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
        if c.max() >= 15 or c.max() < 14: continue
        B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s
        fs = sb[-1]
        if fs < 20480 or fs >= 31744: continue
        bd = int(np.searchsorted(BANDS, fs, side='right') - 1)
        last = B[-21:-1]                    # the 20 boards before the dead one
        F = frame(last); bad = F['off'] | F['cut']; off = F['off']
        r = [1, bad[-1:].any(), bad[-3:].any(), bad[-10:].any(), bad[-20:].any(), off[-10:].any(), 0, 0]
        R[bd] += r
for bd in sorted(R):
    v = R[bd]; n = v[0]
    print(f"deaths at {BANDS[bd]}-{BANDS[bd+1]-1}: {int(n)} games; CUT or OFF on the last board {100*v[1]/n:.0f}%, in the last 3 {100*v[2]/n:.0f}%, last 10 {100*v[3]/n:.0f}%, last 20 {100*v[4]/n:.0f}%; OFF in the last 10 {100*v[5]/n:.0f}%")

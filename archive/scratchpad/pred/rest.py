# deaths in 28672 to 31743 whose last board is neither CUT nor OFF: their shapes
import numpy as np, glob, collections, pickle
ns = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), ns); frame = ns['frame']; SNAKE = ns['SNAKE']
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); inv = np.argsort(SNAKE)
out = []
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int16); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
        if c.max() >= 15 or c.max() < 14: continue
        B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s
        if not (28672 <= sb[-1] < 31744): continue
        last = B[-31:-1]; F = frame(last); bad = F['off'] | F['cut']
        O = F['O'][:, inv]
        out.append(dict(sum=int(sb[-1]), bad_last=bool(bad[-1]), bad_any30=bool(bad.any()), L=int(F['L'][-1]), o=O[-1].tolist(), seqbad=bad.tolist(), dead=B[-1].tolist(), Os=O.tolist()))
pickle.dump(out, open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/rest.pkl', 'wb'))
print(len(out), 'deaths;', sum(not x['bad_last'] for x in out), 'not CUT/OFF on the last board;', sum(not x['bad_any30'] for x in out), 'clean over the last 30')

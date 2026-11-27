# boards of the 64-build stage under the snake tail (cells 0..7 = 14 13 12 10 / 6 7 8 9 in the frame, work cells below 64), with the played afterstate
import numpy as np, glob, pickle, sys
v = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), v); SY = v['SY']
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
PAT = {0: 14, 1: 13, 2: 12, 3: 10, 7: 9, 6: 8, 5: 7, 4: 6}
G = int(sys.argv[1]) if len(sys.argv) > 1 else 6
if G == 7: PAT = {0: 14, 1: 13, 2: 12, 3: 10, 7: 9, 6: 8, 5: 7}
cells = np.array(sorted(PAT)); vals = np.array([PAT[c] for c in cells]); work = np.array([c for c in range(16) if c not in PAT])
rec = []; gid = 0
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]; c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
        if c.max() < 14 or s[0] != s[1]: continue
        gid += 1; B = c[0::2]; A = c[1::2]; n = min(len(B), len(A))
        hb = np.flatnonzero(((B == 11).any(1) & (B == 14).any(1)) | (B.max(1) >= 15)); fb = hb[-1] if len(hb) else -1
        for k, P in enumerate(SY):
            O = B[:n][:, P]; m = (O[:, cells] == vals).all(1) & (O[:, work] < G).all(1)
            for t in np.flatnonzero(m):
                rec.append((gid, int(t), k, O[t].tolist(), A[t][P].tolist(), int(fb > t), len(B) - 1 - t))
pickle.dump(rec, open(f'/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tail/stage{G}.pkl', 'wb'))
enc = lambda t: sum(int(x) << (4 * i) for i, x in enumerate(t))
open(f'/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tail/q{G}.txt', 'w').write(''.join('%016x\n' % b for b in sorted(set(enc(r[3]) for r in rec))))
print(gid, 'games', len(rec), 'stage boards', len(set(r[0] for r in rec)), 'games in the stage')

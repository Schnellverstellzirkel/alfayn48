# every board of every game after the 16384 arrival: OFF / CUT by band and empty cells, against the game's outcome
import numpy as np, glob, collections, sys
ns = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), ns); frame = ns['frame']
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
BANDS = [16384, 20480, 24576, 28672, 30720, 31744, 32768]
which = sys.argv[1]; pat = {'ours': '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin', 'd8': '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'}[which]
A = collections.defaultdict(lambda: np.zeros(4))   # key -> boards, boards in lost games, boards whose game dies within 100 moves, games
G = collections.defaultdict(set)
gid = 0
for f in sorted(glob.glob(pat)):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    Bs = []; meta = []
    for a0, e0 in zip(st, z):
        g = d[a0:e0]
        if len(g) < 6: continue
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
        B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s
        mx = B.max(1)
        if mx.max() < 14: continue
        won = mx.max() >= 15; gid += 1
        keep = np.flatnonzero((mx == 14))
        n = len(B); togo = n - 1 - keep
        Bs.append(B[keep].astype(np.int8)); meta.append(np.c_[np.full(len(keep), gid), sb[keep], np.full(len(keep), int(won)), togo])
    if not Bs: continue
    B = np.concatenate(Bs).astype(np.int16); M = np.concatenate(meta)
    Fs = [frame(B[i:i + 200000]) for i in range(0, len(B), 200000)]
    F = {k: np.concatenate([x[k] for x in Fs]) for k in ('off', 'cut', 'slotv')}; del Fs
    band = np.searchsorted(BANDS, M[:, 1], side='right') - 1
    emp = np.minimum((B == 0).sum(1), 4)
    lab = np.where(F['off'], 2, np.where(F['cut'] & (F['slotv'] > 0), 1, np.where(F['cut'], 3, 0)))
    for bd in range(6):
        for e in range(5):
            for lb in range(4):
                m = (band == bd) & (emp == e) & (lab == lb)
                if not m.any(): continue
                k = (bd, e, lb); lost = M[m, 2] == 0
                A[k] += [m.sum(), lost.sum(), (lost & (M[m, 3] < 100)).sum(), 0]
                G[k] |= set(M[m, 0].tolist())
    print(f, gid, file=sys.stderr)
import pickle; pickle.dump({k: (v, len(G[k])) for k, v in A.items()}, open(f'/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/trace_{which}.pkl', 'wb'))
print(which, gid, 'games')

# techniques agent D: is the 16384 in a corner, board by board, through the 2048 and 1024 builds
import numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
d = np.fromfile(S+'/tech_trace_empty_s3.bin', dtype='<u8'); z = np.flatnonzero(d == 0); st = np.concatenate(([0], z[:-1] + 1))
L = dict(np.load('steps.npz'))
pos = np.where(L['t'] >= 0, st[L['g']] + 2 * L['t'], z[L['g']] - 1)
B = d[pos]
cor = np.zeros(len(B), bool)
for i in (0, 3, 12, 15): cor |= ((B >> np.uint64(4 * i)) & np.uint64(15)) == 14
np.save('cor16.npy', cor)
for s, nm in ((0, '2048 build'), (1, '1024 build')):
    m = L['step'] == s; ix = np.flatnonzero(m); g = L['g'][ix]
    first = np.flatnonzero(np.r_[True, np.diff(g) != 0]); ends = np.r_[first[1:], len(ix)]
    died = L['died'][ix[first]].astype(bool); won = L['won'][ix[first]].astype(bool)
    off = ~cor[ix]
    anyoff = np.add.reduceat(off.astype(int), first) > 0
    shareoff = np.add.reduceat(off.astype(int), first) / (ends - first)
    offent = off[first]
    print(f"\n{nm}: {len(first)} steps")
    for k, msk in (('died', died), ('completed, won', ~died & won), ('completed, lost later', ~died & ~won)):
        print(f"  {k:<22} n={msk.sum():4d} | 16384 off its corner at the entry {offent[msk].mean():.3f} | at some board {anyoff[msk].mean():.3f} | share of boards off {shareoff[msk].mean():.3f}")
    # first off-corner time in the step (fraction), for steps entering in the corner
    for k, msk in (('died', died), ('completed', ~died)):
        fr = []
        for a, b, mk in zip(first, ends, msk):
            if not mk or off[a]: continue
            q = np.flatnonzero(off[a:b])
            if len(q): fr.append(q[0] / (b - a))
        if fr: print(f"  {k}: entered in the corner and left it: {len(fr)} steps, first off board at {np.round(np.percentile(fr, [10, 50, 90]), 2)} of the step")
    # win by off at entry or within the first half
    h = np.array([off[a:a + (b - a) // 2].any() for a, b in zip(first, ends)])
    for lab, x in (('off at entry', offent), ('off in the first half', h), ('never off', ~anyoff)):
        print(f"  {lab:<22}: {x.sum():4d} steps, die in the step {died[x].mean()*100:5.1f}%, game won {won[x].mean()*100:5.1f}%  | rest: die {died[~x].mean()*100:5.1f}%, won {won[~x].mean()*100:5.1f}%")

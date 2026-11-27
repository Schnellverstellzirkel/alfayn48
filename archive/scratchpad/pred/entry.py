# how our games enter OFF/CUT in 24576 to 31743: by the move (the afterstate is already bad) or by the spawn; and was a clean move there
import numpy as np, glob, collections, sys
ns = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), ns); frame = ns['frame']
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/kill.py').read().split('out = open')[0])
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
bad = lambda X: (lambda F: F['off'] | F['cut'])(frame(np.asarray(X, dtype=np.int16).reshape(-1, 16)))
C = collections.Counter(); lost = collections.Counter(); ex = []
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:6]:
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int16); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
        if s[0] != s[1] or c.max() < 14: continue        # need the alternating board / afterstate form
        B = c[0::2]; A = c[1::2]; sb = s[0::2]; n = min(len(B) - 1, len(A))
        won = c.max() >= 15
        sel = np.flatnonzero((B[:n].max(1) == 14) & (sb[:n] >= 24576) & (sb[:n] < 31744))
        if len(sel) == 0: continue
        bB = bad(B[sel]); bA = bad(A[sel]); bN = bad(B[sel + 1])
        for i in np.flatnonzero(~bB & bN):
            t = sel[i]; how = 'move' if bA[i] else 'spawn'
            alt = ''
            if how == 'move':
                bt = tuple(int(x) for x in B[t]); outs = [mv(bt, dd) for dd in range(4)]
                ok = [o for o in outs if o != bt and o != tuple(int(x) for x in A[t])]
                alt = 'clean alternative' if ok and (~bad(ok)).any() else 'no clean alternative'
            k = (how, alt); C[k] += 1; lost[k] += (not won)
            if len(ex) < 12 and how == 'move' and alt == 'clean alternative': ex.append((tuple(int(x) for x in B[t]), tuple(int(x) for x in A[t])))
tot = sum(C.values())
for k, v in C.most_common(): print(k, v, f"{100*v/tot:.0f}%", f"games lost {100*lost[k]/v:.1f}%")
for b, a in ex[:6]:
    print('board / afterstate'); 
    for r in range(4): print('   ' + ' '.join('%x' % x for x in b[4*r:4*r+4]) + '    ' + ' '.join('%x' % x for x in a[4*r:4*r+4]))

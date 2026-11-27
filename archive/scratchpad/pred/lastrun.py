import numpy as np, glob, collections
ns = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), ns); frame = ns['frame']
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/kill.py').read().split('out = open')[0])
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
runs = collections.defaultdict(list); alt = collections.Counter(); emp = collections.Counter()
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int16); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
        if c.max() >= 15 or c.max() < 14 or s[0] != s[1]: continue
        B = c[0::2]; sb = s[0::2]
        if not (28672 <= sb[-1] < 31744): continue
        last = B[-201:-1]; F = frame(last); bad = F['off'] | F['cut']
        if not bad[-1]: continue
        k = 0
        while k < len(bad) and bad[-1 - k]: k += 1
        runs['all'].append(k)
        t = len(B) - 1 - k                  # board index of the last clean board before the final bad run
        if t < 0: continue
        bt = tuple(int(x) for x in B[t]); emp[sum(1 for x in bt if x == 0)] += 1
        outs = [mv(bt, dd) for dd in range(4)]; outs = [o for o in outs if o != bt]
        clean = [o for o in outs if not (lambda F: (F['off'] | F['cut'])[0])(frame(np.array([o], dtype=np.int16)))]
        alt['a clean afterstate existed' if clean else 'every afterstate was CUT/OFF'] += 1
r = np.array(runs['all']); print('final bad run before death, 28672 to 31743:', len(r), 'games; length quartiles', np.percentile(r, [25, 50, 75]), 'share >= 5 moves', (r >= 5).mean(), '>= 20', (r >= 20).mean())
print('at the last clean board:', dict(alt), 'empty cells there:', dict(sorted(emp.items())))

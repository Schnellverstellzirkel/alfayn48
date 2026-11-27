import numpy as np, glob, collections
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
R = [31744, 32256, 32512, 32640, 32704, 32768]
pats = {'ours': '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin', 'd8': '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin',
        'record standalone on our boards': '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/rpl30t_*.out.trace'}
for name, pat in pats.items():
    ent = np.zeros(len(R)); died = np.zeros(len(R))
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 4: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
            if c.max() < 14: continue
            won = c.max() >= 15; fs = s[-1] if not won else 99999
            for i, r in enumerate(R[:-1]):
                if s.max() >= r or won:
                    if (c[s >= r].max(1) == 14).any() or won: ent[i] += 1
            if not won and fs >= R[0]:
                i = np.searchsorted(R, fs, side='right') - 1; died[i] += 1
    print(name + ': rung, games entering, lost in the rung (% of entering)')
    print('   ' + ' | '.join(f"{R[i]}-{R[i+1]-1}: {int(ent[i])} {100*died[i]/max(ent[i],1):.1f}%" for i in range(len(R) - 1)) + f" | lost at 32768 and up without the tile: {int(died[-1])} = {100*died[-1]/max(ent[0],1):.1f}% of 31744 entries")

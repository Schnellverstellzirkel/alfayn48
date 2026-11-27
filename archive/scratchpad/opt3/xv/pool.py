# data agent 2026-11-27 14:05: probe pool for the exact 2-against-4 check = the spawn children of the real afterstates at 32640..32767
# (children.bin) plus 2,000 boards of the 11-27 sq8y probe with their values, to check that the re-solve gives the same values.
import numpy as np
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/xv'
k = np.fromfile(f'{S}/children.bin', '<u8'); L = open('/mnt/steamlibrary/g2048math/chain/sq8y_probe_vals.txt').readlines()
chk = [l for i, l in enumerate(L) if i % (len(L) // 2000) == 0][:2000]; open(f'{S}/check_old.txt', 'w').writelines(chk)
c = np.array([int(l[:16], 16) for l in chk], dtype='<u8'); p = np.unique(np.concatenate([k, c])); p.tofile(f'{S}/probe_xv.bin')
ts = lambda b: sum(1 << ((b >> (4 * i)) & 15) for i in range(16) if (b >> (4 * i)) & 15)
s = np.array([ts(int(b)) for b in k]); print(len(p), 'boards in the pool;', len(k), 'children, sums', s.min(), 'to', s.max(), ';', int((s >= 32742).sum()), 'children at 32742 and up (the ring domain)')

# data agent 2026-11-27 16:38 (coordinator: record-table status): the size of an arrangement list for a last-stage table in d8's layout.
# Boards of real play from the 31744 arrival to the end, d8 (macroxue, traces from empty) against ours (the first 1,000 base games):
# distinct arrangements, up to symmetry, of the tiles of 256 and more (uni8q's G = 8: its list has 956 arrangements in 10 families), and how
# many arrangements hold 99%, 99.9% and all of the boards.
import numpy as np, glob
SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
def nib(a): return ((a[:, None] >> SH) & np.uint64(15)).astype(np.int64)
I = np.arange(16).reshape(4, 4); PERMS = []
g = I.copy()
for _ in range(4):
    g = np.rot90(g); PERMS.append(g.flatten()); PERMS.append(g[:, ::-1].flatten())
def canon(c, G):
    c = np.where(c >= G, c, 0); keys = [(c[:, p].astype(np.uint64) << SH).sum(1) for p in PERMS]; return np.minimum.reduce(keys)
def late(w):
    z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1]); out = []; n = 0
    for a, b in zip(s0, z):
        B = w[a:b][0::2]
        if len(B) == 0: continue
        B = B[max(0, len(B) - 3000):]; c = nib(B); ts = np.where(c > 0, np.left_shift(1, c), 0).sum(1); m = ts >= 31744
        if m.any(): out.append(c[m]); n += 1
    return out, n
def report(name, cs, n):
    c = np.concatenate(cs)
    for G in (8, 9, 10):
        k, cnt = np.unique(canon(c, G), return_counts=True); o = np.argsort(-cnt); cum = np.cumsum(cnt[o]) / cnt.sum()
        print(f'{name}: {n} games, {len(c)} boards from 31744; tiles of {1 << G} and more: {len(k)} arrangements; 90% of boards in {int(np.searchsorted(cum, 0.9)) + 1}, 99% in {int(np.searchsorted(cum, 0.99)) + 1}, 99.9% in {int(np.searchsorted(cum, 0.999)) + 1}; seen once {int((cnt == 1).sum())}')
cs, n = [], 0
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    o, k = late(np.fromfile(f, '<u8')); cs += o; n += k
report('d8', cs, n)
w = np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_500_30001.tr', '<u8'); o1, k1 = late(w)
w = np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_500_30002.tr', '<u8'); o2, k2 = late(w)
report('ours', o1 + o2, k1 + k2)

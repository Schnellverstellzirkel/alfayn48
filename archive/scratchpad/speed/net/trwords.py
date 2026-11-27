import sys, numpy as np
f = sys.argv[1]; los = [int(x) for x in sys.argv[2:]]
a = np.fromfile(f, dtype='<u8'); n = len(a)
z = np.flatnonzero(a == 0)                       # game ends
ts = np.zeros(n, dtype=np.uint64)
for i in range(16):
    k = ((a >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64)
    ts += np.where(k > 0, np.left_shift(1, k), 0).astype(np.uint64)
gid = np.searchsorted(z, np.arange(n))           # game of each word
start = np.concatenate(([0], z[:-1] + 1)); pos = np.arange(n) - start[np.minimum(gid, len(z) - 1)]
print(f"{f}: {n} words, {len(z)} games, {n * 8 / 1e6:.0f} MB")
for lo in los:
    # a word is kept if it is not a separator and no board (even position) at or before it in its game has tsum >= lo
    bad = (a != 0) & (pos % 2 == 0) & (ts >= lo)
    cut = np.full(len(z), np.iinfo(np.int64).max); g = gid[bad]; p = pos[bad]
    np.minimum.at(cut, g, p)
    kept = (a != 0) & (gid < len(z)) & (pos < cut[np.minimum(gid, len(z) - 1)])
    print(f"LO {lo}: {kept.sum()} words kept, {kept.sum() * 8 / 1e6:.0f} MB ({100 * kept.sum() / n:.1f}%)")

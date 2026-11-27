import sys, numpy as np
f = sys.argv[1]; los = [int(x) for x in sys.argv[2:]]
a = np.memmap(f, dtype='<u8', mode='r'); n = len(a)
z = np.flatnonzero(a == 0); s = 0; kept = {lo: 0 for lo in los}
for e in z:
    g = np.array(a[s:e]); b = g[0::2]; ts = np.zeros(len(b), dtype=np.int64)
    for i in range(16):
        k = ((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); ts += np.where(k > 0, np.left_shift(1, k), 0)
    for lo in los:
        c = np.flatnonzero(ts >= lo); kept[lo] += len(g) if len(c) == 0 else 2 * int(c[0])
    s = e + 1
print(f"{f}: {n} words, {len(z)} games, {n * 8 / 1e6:.0f} MB")
for lo in los: print(f"LO {lo}: {kept[lo]} words kept, {kept[lo] * 8 / 1e6:.1f} MB ({100 * kept[lo] / n:.2f}%)")

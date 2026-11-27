# count valid entries of macroxue's table: base file plus its .dK deltas (a delta chunk replaces the base chunk)
import sys, os, glob, numpy as np
base = sys.argv[1]; K = 512
hdr = np.fromfile(base, dtype='<u8', count=4); nch = int(hdr[2]); used = int(hdr[3])
bm = ((nch + 7) // 8 + 4095) // 4096 * 4096
bits = np.unpackbits(np.fromfile(base, dtype=np.uint8, count=(nch + 7) // 8, offset=4096), bitorder='little')[:nch]
idx = np.flatnonzero(bits)
assert len(idx) == used, (len(idx), used)
cnt = np.zeros(nch, np.int16); have = np.zeros(nch, bool)
m = np.memmap(base, dtype='<u2', mode='r', offset=4096 + bm)
S = 1 << 16
for a in range(0, used, S):
    x = np.asarray(m[a * K:min(used, a + S) * K]).reshape(-1, K)
    cnt[idx[a:a + len(x)]] = ((x >> 2) <= 16000).sum(axis=1); have[idx[a:a + len(x)]] = True
print(f"base {base}: chunks {used}, valid {int(cnt.sum(dtype=np.int64))}")
ds = sorted(glob.glob(base + '.d*'), key=lambda f: int(f.rsplit('.d', 1)[1]) if f.rsplit('.d', 1)[1].isdigit() else 1 << 30)
for f in ds:
    if not f.rsplit('.d', 1)[1].isdigit(): continue
    h = np.fromfile(f, dtype='<u8', count=2); n = int(h[1]); ib = (n * 8 + 4095) // 4096 * 4096
    di = np.fromfile(f, dtype='<u8', count=n, offset=4096).astype(np.int64)
    dm = np.memmap(f, dtype='<u2', mode='r', offset=4096 + ib)
    new = (~have[di]).sum()
    for a in range(0, n, S):
        x = np.asarray(dm[a * K:min(n, a + S) * K]).reshape(-1, K)
        cnt[di[a:a + len(x)]] = ((x >> 2) <= 16000).sum(axis=1)
    have[di] = True
    print(f"after {os.path.basename(f)}: delta chunks {n} (new {new}), chunks {int(have.sum())}, valid {int(cnt.sum(dtype=np.int64))}")
c = cnt[have]
print(f"chunks with under 10% valid: {int((c < 52).sum())}; bytes at save threshold 0.1: {int((c >= 52).sum()) * 1024 / 2**30:.2f} GiB, all chunks {len(c) * 1024 / 2**30:.2f} GiB")

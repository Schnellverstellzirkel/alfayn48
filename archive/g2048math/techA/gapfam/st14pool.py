# st14pool.py (techniques agent A, 2026-11-24): the pool for the st14 stage list (make the 16384 with an 8192 on top). Data's closure showed
# that the gap images alone stop near tile sum 14600 (originals above are covered by st13c), so the list misses the top of the stage.
# Pool = the gap images (img.bin) + the real boards of our games with largest tile 8192 and tile sum 12288 or more (the stage itself,
# played to its end), from the r4 traces. Writes st14pool.bin (u64).
import numpy as np, sys
G = '/mnt/steamlibrary/g2048math/techA/gapfam'; out = [np.fromfile(f'{G}/img.bin', dtype='<u8')]
for f in sys.argv[1:]:
    d = np.fromfile(f, dtype='<u8'); d = d[d != 0]; s = np.zeros(len(d), np.int64); mx = np.zeros(len(d), np.int64)
    for c in range(16):
        v = ((d >> np.uint64(4 * c)) & np.uint64(15)).astype(np.int64); s += np.where(v > 0, 1 << v, 0); mx = np.maximum(mx, v)
    k = (mx == 13) & (s >= 12288); out.append(d[k]); print(f, len(d), 'kept', int(k.sum()), 'from 14592', int((k & (s >= 14592)).sum()))
p = np.concatenate(out); p.tofile(f'{G}/st14pool.bin'); print('pool', len(p))

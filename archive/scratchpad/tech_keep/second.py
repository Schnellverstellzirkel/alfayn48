# techniques agent A, 2026-11-22 (THEORY 9.55 question): with the 16384 in a corner, where is the second-largest tile? Cells along
# the 16384's edges: next to it (distance 1), the middle (2), the far corner (3), or off both edges. By tile-sum band, d8 against ours.
import numpy as np, glob
SH = np.arange(16, dtype=np.uint64) * np.uint64(4); POW = np.array([0] + [1 << k for k in range(1, 16)], dtype=np.int64)
EDGE = {0: {1: 1, 2: 2, 3: 3, 4: 1, 8: 2, 12: 3}, 3: {2: 1, 1: 2, 0: 3, 7: 1, 11: 2, 15: 3}, 12: {13: 1, 14: 2, 15: 3, 8: 1, 4: 2, 0: 3}, 15: {14: 1, 13: 2, 12: 3, 11: 1, 7: 2, 3: 3}}
BANDS = [16384, 18432, 20480, 22528, 24576, 26624, 28672, 30720, 32768]
def run(files, step):
    cnt = np.zeros((8, 5))
    for f in files:
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for gi, (a, e) in enumerate(zip(st, z)):
            if gi % step: continue
            b = d[a:e][0::2]; C = ((b[:, None] >> SH) & np.uint64(15)).astype(np.int64)
            m = (C.max(1) == 14) & ((C == 14).sum(1) == 1); C = C[m]
            if not len(C): continue
            ts = POW[C].sum(1); band = np.searchsorted(BANDS, ts, side='right') - 1
            sec = np.sort(C, 1)[:, -2]; p14 = np.argmax(C == 14, 1)
            for i in range(len(C)):
                c = p14[i]
                if c not in EDGE: k = 4
                else:
                    js = [j for j, v in EDGE[c].items() if C[i, j] == sec[i]]
                    k = min(EDGE[c][j] for j in js) if js else 0
                cnt[min(band[i], 7), k if k < 4 else 4] += 1
    return cnt
ours = [f'/mnt/steamlibrary/g2048math/traces/r4_s{s}.bin' for s in range(30009, 30012)]
d8 = sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))[:20]
for name, fs, step in (('ours', ours, 3), ('d8', d8, 1)):
    c = run(fs, step); print(f"{name}: second-largest tile relative to the cornered 16384 (share of boards): off its edges | next to it | middle | far corner | 16384 not in a corner")
    for k in range(8):
        n = c[k].sum()
        if n: print(f"   sum {BANDS[k]:>5}: {n:8.0f} boards | " + " | ".join(f"{100*c[k][j]/n:4.0f}%" for j in (0, 1, 2, 3, 4)))

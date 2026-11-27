# data agent 2026-11-24: reach mass on boards with a gap below the largest tile, by tile sum.
# IN: (u64 board, f64 weight) records (closp_adv.bin). Free tiles are tiles below 256 (levels 1..7).
# Three readings per tile-sum band:
#   gapfree: some level in 1..(largest free level - 1) is missing (the largest free tile is kept, a shift closes the gap)
#   gap17:   some level 1..7 is missing among free tiles (Lean's no-gap test fails)
#   gaptop:  some level in 1..(largest tile - 1) is missing on the whole board
import sys, numpy as np
r = np.memmap(sys.argv[1], dtype=[('b', '<u8'), ('w', '<f8')], mode='r')
band = int(sys.argv[2]) if len(sys.argv) > 2 else 256
acc = {}
jh = {}
tot = np.zeros(4)
for i in range(0, len(r), 1 << 20):
    c = r[i:i + (1 << 20)]; b = c['b'].astype(np.uint64); w = c['w']
    e = np.stack([((b >> np.uint64(4 * k)) & np.uint64(15)).astype(np.int64) for k in range(16)], 1)
    s = np.where(e > 0, 1 << e, 0).sum(1)
    pres = np.zeros((len(b), 16), bool)
    for k in range(16): pres[np.arange(len(b)), e[:, k]] = True
    pres[:, 0] = False
    lv = np.arange(16)
    free = np.where(pres & (lv < 8), lv, 0).max(1)
    top = e.max(1)
    miss_below = lambda m: ((~pres) & (lv >= 1) & (lv[None, :] < m[:, None])).any(1)
    gf = miss_below(free); g17 = ((~pres[:, 1:8])).any(1); gt = miss_below(top)
    key = s // band
    miss17 = ~pres[:, 1:8]; j = np.where(miss17.any(1), miss17.argmax(1) + 1, 0)  # Lean's gap level: lowest missing of 1..7, 0 = no gap
    for jj in range(8):
        m = np.bincount(key, weights=w * (j == jj))
        for k in np.nonzero(m)[0]: jh.setdefault(k, np.zeros(8))[jj] += m[k]
    for arr, j in ((np.ones(len(b), bool), 0), (gf, 1), (g17, 2), (gt, 3)):
        m = np.bincount(key, weights=w * arr)
        for k in np.nonzero(m)[0]: acc.setdefault(k, np.zeros(4))[j] += m[k]
        tot[j] += (w * arr).sum()
print(f"{len(r)} boards, advised mass {tot[0]:.5f} a game; gap below the largest free tile {tot[1]:.5f} ({100*tot[1]/tot[0]:.2f}%), "
      f"some level 1..7 missing {tot[2]:.5f} ({100*tot[2]/tot[0]:.2f}%), gap below the largest tile {tot[3]:.5f} ({100*tot[3]/tot[0]:.2f}%)")
print(f"tile sum band (x{band}) | mass | gap below largest free | level 1..7 missing | gap below largest tile")
for k in sorted(acc):
    a = acc[k]
    print(f"{k*band:>6}-{(k+1)*band-1:<6} | {a[0]:.5f} | {100*a[1]/a[0]:6.2f}% | {100*a[2]/a[0]:6.2f}% | {100*a[3]/a[0]:6.2f}%")
print("gap level j (lowest of 1..7 missing; 0 = no gap), share of the band's mass")
print(f"tile sum band (x{band}) | mass | " + " | ".join(f"j={x}" for x in range(8)))
jt = np.zeros(8)
for k in sorted(jh):
    a = jh[k]; jt += a
    print(f"{k*band:>6}-{(k+1)*band-1:<6} | {a.sum():.5f} | " + " | ".join(f"{100*x/a.sum():6.2f}%" for x in a))
print("all bands | %.5f | " % jt.sum() + " | ".join(f"{100*x/jt.sum():6.2f}%" for x in jt))

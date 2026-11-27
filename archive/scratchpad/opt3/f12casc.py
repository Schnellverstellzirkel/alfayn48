# data agent 2026-11-26 03:30: where the cascade is safe. In each rung-4 game, the first board to move that holds 16384 8192 4096 once
# each and two 2048s (the --dup 11 terminal); its formation = the cells of the tiles of 2048 and above with their values, least of the 8
# turns. Real win = a 32768 appears later. Prints formations by count with their real win rate; writes OUT.txt 'hex count wins'.
import numpy as np, sys, glob, collections
def fsym(b, k):
    if k & 4:
        a = (b & 0xF0F00F0FF0F00F0F) | ((b & 0x0000F0F00000F0F0) << 12) | ((b & 0x0F0F00000F0F0000) >> 12)
        b = (a & 0xFF00FF0000FF00FF) | ((a & 0x00FF00FF00000000) >> 24) | ((a & 0x00000000FF00FF00) << 24)
    if k & 1: b = ((b & 0xF000F000F000F000) >> 12) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x000F000F000F000F) << 12)
    if k & 2: b = (b >> 48) | ((b >> 16) & 0xFFFF0000) | ((b << 16) & 0xFFFF00000000) | ((b << 48) & 0xFFFF000000000000)
    return b & 0xFFFFFFFFFFFFFFFF
cnt = collections.Counter(); win = collections.Counter(); ng = 0
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d = np.fromfile(f, dtype='<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z + 1]; en = np.r_[z, len(d)]
    e = [((d >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)]
    c11 = sum((x == 11).astype(np.int8) for x in e); c12 = sum((x == 12).astype(np.int8) for x in e); c13 = sum((x == 13).astype(np.int8) for x in e); c14 = sum((x == 14).astype(np.int8) for x in e); h15 = sum((x == 15).astype(np.int8) for x in e) > 0
    ok = (c11 == 2) & (c12 == 1) & (c13 == 1) & (c14 == 1)
    for a, b in zip(st, en):
        if b - a < 2: continue
        idx = a + 2 * np.flatnonzero(ok[a:b:2])
        if len(idx) == 0: continue
        ng += 1; x = int(d[idx[0]]); top = 0
        for i in range(16):
            v = (x >> (4 * i)) & 15
            if v >= 11: top |= v << (4 * i)
        k = min(fsym(top, s) for s in range(8)); cnt[k] += 1; win[k] += int(h15[a:b].any())
tot = sum(cnt.values()); tw = sum(win.values())
print(f'{ng} games reach two 2048s with the walls; real win {tw / tot:.4f}; {len(cnt)} formations')
with open(sys.argv[1], 'w') as o:
    for k, n in cnt.most_common(): o.write(f'{k:016x} {n} {win[k]}\n')
acc = 0
for k, n in cnt.most_common(12):
    acc += n; print(f'  {k:016x} {n:5d} games ({acc / tot:.3f} cum), real win {win[k] / n:.4f}')
for thr in [0.995, 0.999, 1.0]:
    s = [(k, n) for k, n in cnt.items() if n >= 20 and win[k] / n >= thr]; m = sum(n for _, n in s)
    print(f'formations seen 20+ times with real win >= {thr}: {len(s)}, holding {m / tot:.4f} of the games; the rest win {(tw - sum(win[k] for k, _ in s)) / max(1, tot - m):.4f}')

# data's probability-weighted closure (closp_adv.bin, read only): the advised-board mass on boards without a gap (every free level
# 1..7 present among the tiles below 256), and how many no-gap boards carry 90 .. 99.999% of that mass
import numpy as np, sys
d = np.memmap(sys.argv[1], dtype=[('b', '<u8'), ('w', '<f8')], mode='r'); N = len(d); ws = []; tot = 0.0; ngm = 0.0; ngn = 0
for s in range(0, N, 1 << 24):
    c = np.array(d[s:s + (1 << 24)]); b = c['b']; w = c['w']; tot += w.sum(); pres = np.zeros(len(b), np.uint32)
    for i in range(16):
        e = ((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.uint32); m = (e >= 1) & (e <= 7); pres |= np.where(m, np.uint32(1) << (e - 1), 0).astype(np.uint32)
    ng = pres == 127; ws.append(w[ng]); ngm += w[ng].sum(); ngn += int(ng.sum())
w = np.sort(np.concatenate(ws))[::-1]; cs = np.cumsum(w)
print(f'{N} advised boards, mass {tot:.4f} per arrival; without a gap {ngn} boards ({100*ngn/N:.2f}%), mass {ngm:.4f} ({100*ngm/tot:.2f}% of the advised mass)')
for f in (0.9, 0.99, 0.999, 0.9999, 0.99999):
    k = int(np.searchsorted(cs, f * cs[-1])) + 1; print(f'  {f}: {k} no-gap boards (reach >= {w[k-1]:.3e}), {k/13805648640:.2e} of the union no-gap states')

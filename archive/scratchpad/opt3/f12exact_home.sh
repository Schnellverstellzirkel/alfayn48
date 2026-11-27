#!/bin/bash
# data agent 2026-11-26 03:35 (copy of f12exact.sh with the home cascade guard: the --dup 11 win counts only in the 16 two-2048 formations that real rung-4 play converts at 99.5% or more, f12casc_home.txt; other doubled boards are worth 0). Exact stop leaf for free12 policy iteration I (arg: I). The last-stage list as uni68a (G = 6, 8 from
# 32256, arrangements seen 10 times on the boards of tile sum 31744 and more), rebuilt from the rung-4 traces (boards only) plus
# traces3.bin, two 2048s (the cascade started) counted as won (--dup 11, the free12 win; it drops the costly cascade families). repr_blkuprobe probes the stop boards of pass A, the 5,567 rung-4 arrivals (real labels) and pl_31744 (uni68a gave 0.81823).
SP=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; I=$1
cd /home/amipo/workspace/Glass-of-water/g2048
[ -f $S/exact/r4_late.u64 ] || python3 -c "
import numpy as np, glob
out = []
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d = np.fromfile(f, dtype='<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z + 1]; en = np.r_[z, len(d)]
    keep = np.zeros(len(d), bool)
    for a, b in zip(st, en): keep[a:b:2] = True
    keep &= d != 0; x = d[keep]; ts = np.zeros(len(x), np.int64)
    for i in range(16): e = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); ts += np.where(e > 0, np.left_shift(1, e), 0)
    out.append(x[ts >= 31744])
x = np.concatenate(out); x.tofile('$S/exact/r4_late.u64'); print(len(x), 'rung-4 boards of tile sum 31744 and more')"
python3 -c "
import numpy as np
a = np.fromfile('$S/f12pi/it${I}_stop.u64', dtype='<u8'); z = np.load('$S/f12stop_r4.npz'); p = np.fromfile('$SP/pl_31744.bin', dtype='<u8')
x = np.unique(np.concatenate([a, z['board'].astype('<u8'), p])); x.tofile('$S/exact/it${I}_probe_h.u64'); print(len(a), 'stop boards,', len(x), 'probe boards in all')"
/usr/bin/time -f "%e s %M KB" target/release/repr_blkuprobe 6 $S/exact/r4_late.u64,$SP/traces3.bin --smin 31744 --min 10 --dup 11 --homed $(cat $S/f12casc_home.txt) --gsteps 0:6,32256:8 --u16 --probe $S/exact/it${I}_probe_h.u64 --probebin $S/exact/it${I}_exact_home.bin 2>&1 | grep -v "^   family\|^  tile sum" | cut -c1-300
python3 -c "
import numpy as np
v = np.fromfile('$S/exact/it${I}_exact_home.bin', dtype=np.dtype([('b','<u8'),('v','<f4')])); d = dict(zip(v['b'].tolist(), v['v'].tolist()))
p = np.fromfile('$SP/pl_31744.bin', dtype='<u8'); pv = [d[int(b)] for b in p if int(b) in d]; print('pl_31744: %d of %d in the table, mean exact value %.5f (uni68a 0.81823 on 3686 of 3832)' % (len(pv), len(p), np.mean(pv)))
z = np.load('$S/f12stop_r4.npz'); B = z['board']; y = z['real'].astype(float); m = np.array([int(b) in d for b in B]); e = np.array([d.get(int(b), np.nan) for b in B])
print('rung-4 arrivals: %d of %d in the table, real win %.4f there (%.4f outside), mean exact %.4f' % (m.sum(), len(B), y[m].mean(), y[~m].mean() if (~m).any() else float('nan'), np.nanmean(e)))
ll = lambda q, y: -np.mean(y * np.log(q) + (1 - y) * np.log(1 - q)); q = np.clip(e[m], 0.02, 0.98)
print('log loss on the arrivals in the table: constant %.5f, exact value %.5f' % (ll(np.full(m.sum(), y[m].mean()), y[m]), ll(q, y[m])))
for lo, hi in [(0, 0.6), (0.6, 0.75), (0.75, 0.8), (0.8, 0.83), (0.83, 0.85), (0.85, 1.01)]:
    s = (e[m] >= lo) & (e[m] < hi); print('  exact [%.2f, %.2f): %d arrivals, real win %.3f' % (lo, hi, s.sum(), y[m][s].mean() if s.any() else float('nan')))"

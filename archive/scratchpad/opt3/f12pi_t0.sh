#!/bin/bash
# data agent 2026-11-25 22:50: repr_freesolve7 FREE_PI test on iteration 0 (f94 placeholder moves; no live moves yet): the values are
# V_L^pi, V_U^pi of the played policy, cut children (0, 1), the border only at the 31744 stop. Counts certified overrides (Q_L alt >
# Q_U played) and the loose arm (Q_L alt > Q_L played + 1e-2). Deviations at 1/1024 as in f12pi0.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f12pi
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
FREE_PI=1 FREE_OPEN0=0.0009765625 FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_GAINDUMP=$D/gaint0.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=60000000 FREE_LMAX=10000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve7 $S/f12pol/roots562.bin 100000 2>&1 | grep -v "^  round" | cut -c1-400
python3 - <<PY
import numpy as np
g = np.fromfile('$D/gaint0.bin', dtype=np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4')]))
has = g['a'] != 0; w = g['qu'] - g['ql']; gl = g['qa'] - g['ql']
print(len(g), 'states with policy weight;', int(has.sum()), 'with another move')
print('width of the played move: quantiles 10/50/90 %:', np.percentile(w, [10, 50, 90]).round(4))
print('Q_L alt - Q_L played: quantiles 50/90/99 %:', np.percentile(gl[has], [50, 90, 99]).round(4), 'share > 0: %.4f' % (gl[has] > 0).mean())
for lo in [0, 1e-3, 1e-2, 3e-2, 1e-1]: m = has & (w <= lo + 1e-9) if lo else has & (w <= 1e-6); print(f'played width <= {lo:g}: {int(m.sum())} states, certified among them {int((m & (g["qa"] > g["qu"])).sum())}')
PY

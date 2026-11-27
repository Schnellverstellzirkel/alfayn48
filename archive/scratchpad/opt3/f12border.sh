#!/bin/bash
# data agent 2026-11-25 22:45, ideas round BEST: bootstrap the free12 floor. repr_freesolve5 round 0 from the 562 roots at 2^-25, twice:
# (L) cut states count 0 (V_L, as f12pol_r0), (B) cut states take our real stage win rate at their tile sum (f12_border.txt, 5,614
# traced games). Calibration check: the B root mean against our real 0.810. Both policies dumped (f12pol/b25_L, b25_B), sorted, ported,
# and compared state by state. Peak about 3 GB.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12pol
for arm in L B; do echo "=== arm $arm"
  env $( [ $arm = B ] && echo FREE_BORDER=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_border.txt ) FREE_DUMP=$D/b25_$arm CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=60000000 FREE_LMAX=10000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve5 $D/roots562.bin 100000 2>&1 | grep -v "^  round" | cut -c1-330
  python3 -c "
import numpy as np
d = np.dtype([('k','<u8'),('best','u1'),('near','u1')]); f = '$D/b25_${arm}_r0.bin'; p = np.fromfile(f, dtype=d); p = p[np.argsort(p['k'], kind='stable')]; assert (np.diff(p['k']) > 0).all(); p.tofile(f); print(f, len(p), 'sorted')"
  python3 $D/port.py $D/b25_${arm}_r0.bin $D/b25_${arm}_r0_ref.txt | tail -1; done
python3 -c "
import numpy as np
d = np.dtype([('k','<u8'),('best','u1'),('near','u1')]); a = np.fromfile('$D/b25_L_r0.bin', dtype=d); b = np.fromfile('$D/b25_B_r0.bin', dtype=d)
c, ia, ib = np.intersect1d(a['k'], b['k'], assume_unique=True, return_indices=True)
x = a[ia]; y = b[ib]; diff = x['best'] != y['best']; out = (x['near'] & y['best']) == 0
print(len(a), 'L states,', len(b), 'B states,', len(c), 'in both; best differs on %.4f; B best outside L near set on %.4f' % (diff.mean(), out.mean()))"

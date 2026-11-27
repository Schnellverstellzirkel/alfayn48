#!/bin/bash
# cas1.sh (Lean 2026-11-27, coordinator 10:50): exact cascade solves on each player's own arrangements (G 6, tiles of 64 and more
# listed as seen at 30592 and up, the 2048 made = 1, no dup shortcut, hcap 80, scap 31232, u16), exits at 0 (lower) and at 1 (upper),
# at P4 0.1 and 0.2, each valued at its own real entries (the first board at 30592 of each game). Output lean_sq/cas1_*.txt.
L=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release
for P in us d8; do for V in 0 1; do for Q in 0.1 0.2; do
  N=cas1_${P}_o${V}_p$Q; G2048_P4=$Q /usr/bin/time -f "%e s %M KB" $T/blkud 6 $L/cas_${P}_pool.bin --smin 30592 --target 11 --scap 31232 --hcap 80 --u16 --outv $V --probe $L/cas_${P}_ent.bin $L/$N.txt > $L/$N.log 2>&1
  echo "$N: $(grep -E ' s [0-9]+ KB' $L/$N.log) $(python3 -c "
import numpy as np; v=[float(l.split()[1]) for l in open('$L/$N.txt') if l.strip() and not l.startswith('#')]; v=np.array(v); print(len(v), 'entries,', int(np.isnan(v).sum()), 'not in the table, mean exact value %.5f' % np.nanmean(v))")"; done; done; done

#!/bin/bash
# cas3.sh (Lean 2026-11-27): the three cascade plans (our real arrangements, d8's real arrangements, our frame with two branches)
# with a structure-keeping win: the 2048 made counts only with the 16384 in a corner and the 8192 beside it on the edge
# (--homew 00000000000000de, any turn; otherwise 0). Exits at 0, P4 0.1 and 0.2, each at its own real entries.
L=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release
for P in us d8 2b; do for Q in 0.1 0.2; do
  if [ $P = 2b ]; then A="$L/cas_us_pool.bin --arrin $L/cas_2b_arr.bin"; E=$L/cas_us_ent.bin; else A="$L/cas_${P}_pool.bin"; E=$L/cas_${P}_ent.bin; fi
  N=cas3_${P}_p$Q; G2048_P4=$Q /usr/bin/time -f "%e s %M KB" $T/blkud 6 $A --smin 30592 --target 11 --scap 31232 --hcap 80 --u16 --outv 0 --homew 00000000000000de --away 0 --probe $E $L/$N.txt > $L/$N.log 2>&1
  echo "$N: $(grep -E ' s [0-9]+ KB' $L/$N.log) $(python3 -c "
import numpy as np; v=np.array([float(l.split()[1]) for l in open('$L/$N.txt') if l.strip() and not l.startswith('#')]); print(len(v), 'entries,', int(np.isnan(v).sum()), 'not in the table, mean exact value %.5f' % np.nanmean(v))")"; done; done

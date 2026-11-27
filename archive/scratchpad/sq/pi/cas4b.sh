#!/bin/bash
# cas4b.sh (a copy of cas4.sh, the rates outer, run on one core; entries and lists from genvar2.py) (Lean 2026-11-27, coordinator 11:10): the plan family of genvar.py (ref, a, b, c, d), same solver settings as cas3.sh
# (structure-keeping win: the 2048 made with the 16384 and 8192 a corner pair), at P4 0.1 (with masks, for the end-board play) and 0.2.
L=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; MK=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/casmask
mkdir -p $MK
for Q in 0.1 0.2; do for V in ref a b c d; do
  N=cas4_${V}_p$Q; X=""; [ $Q = 0.1 ] && { rm -rf $MK/v$V; X="--maskout $MK/v$V --eps 0.0002"; }
  G2048_P4=$Q /usr/bin/time -f "%e s %M KB" $T/blkud 6 $L/cas_v${V}_ent.bin --arrin $L/cas_v${V}_arr.bin --smin 30592 --target 11 --scap 31232 --hcap 80 --u16 --outv 0 --homew 00000000000000de --away 0 $X --probe $L/cas_v${V}_ent.bin $L/$N.txt > $L/$N.log 2>&1
  echo "$N: $(grep -E ' s [0-9]+ KB' $L/$N.log) $(python3 -c "
import numpy as np; v=np.array([float(l.split()[1]) for l in open('$L/$N.txt') if l.strip() and not l.startswith('#')]); print(len(v), 'entries,', int(np.isnan(v).sum()), 'not in the table, mean exact value %.5f' % np.nanmean(v))")"; done; done
du -sh $MK

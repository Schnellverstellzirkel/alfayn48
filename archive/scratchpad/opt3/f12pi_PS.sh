#!/bin/bash
# data agent 2026-11-26 04:55: strict stop leaf for iteration I (arg: I). repr_freesolve11 FREE_PI with FREE_STOPSTRICT=1: a stop board
# without an exact value takes (0, 1), not the layout fit. SB: the dup-11 exact leaf (for Q_U of the live move), with FREE_STOPMISS (the
# reach at the stop with and without an exact value, and the missed boards by reach, itI_stopmiss.bin). SH: the home-guarded exact leaf
# (for Q_L of the alternative). Then f12pi_guard2.py joins B, H, SB and SH.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f12pi; I=$1; O=0.0009765625
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for L in SB SH; do echo "=== leaf $L"; T=$D/it${I}${L}; X=$S/exact/it${I}_exact.bin; [ $L = SH ] && X=$S/exact/it${I}_exact_home.bin
  env $( [ $L = SB ] && echo FREE_STOPMISS=$D/it${I}_stopmiss.bin ) FREE_STOPSTRICT=1 FREE_STOPVAL=$X FREE_PI=1 FREE_STOPFIT=$S/f12stopfit.txt FREE_POLICY=$D/live.bin FREE_OPEN0=$O FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_GAINDUMP=${T}_gain.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=90000000 FREE_LMAX=12000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve11 $S/f12pol/roots562.bin 100000 2>&1 | grep -v "^  round" | grep -E "exact|stop lookups|reach at the stop|PI,|lambda|KB|panicked|FREE_RMAX" | cut -c1-420
  python3 $S/f12pi_stores2.py $T; done
python3 $S/f12pi_guard2.py $I

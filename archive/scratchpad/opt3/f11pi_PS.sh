#!/bin/bash
# data agent 2026-11-26 06:20: strict evaluation of the late free11 window, iteration I (args: I [T] [N]); as f12pi_PS.sh with
# repr_freesolve12 FREE_STAGE11 from roots11_T.bin: SB (dup-11 exact leaf, stop boards without one at 0 and 1, FREE_STOPMISS) for Q_U of
# the live move, SH (home-guarded exact leaf, same) for Q_L of the alternative; A (13:35): the layout leaf, the logistic fit on the live
# player's real outcomes at 31744, for the boundary check, with the boards of the states (repr_freesolve13 FREE_BOARDDUMP, 15:55); then f11pi_guard3.py and certsplit.py (by tile sum band, far and both-leaf stores).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f11pi; I=$1; T=${2:-1536}; N=${3:-562}
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for L in SB SH A; do echo "=== leaf $L"; P=$D/it${I}${L}; X=$S/exact/f11it${I}_exact.bin; [ $L = SH ] && X=$S/exact/f11it${I}_exact_home.bin; V="FREE_STOPSTRICT=1 FREE_STOPVAL=$X"; [ $L = A ] && V=""
  env $( [ $L = SB ] && echo FREE_STOPMISS=$D/it${I}_stopmiss.bin ) $( [ $L = A ] && echo FREE_BOARDDUMP=$D/it${I}A_boards.bin ) FREE_STAGE11=1 $V FREE_PI=1 FREE_STOPFIT=$S/f12stopfit.txt FREE_POLICY=$D/live.bin FREE_OPEN0=0.0009765625 FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_GAINDUMP=${P}_gain.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=120000000 FREE_LMAX=40000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve13 $S/f11/roots11_$T.bin $N 2>&1 | grep -E "exact|stop lookups|reach at the stop|PI,|lambda|KB|panicked|FREE_RMAX" | cut -c1-420
  python3 $S/f12pi_stores2.py $P; done
python3 $S/f11pi_guard3.py $I
python3 $S/certsplit.py $D $I
python3 $S/devmap.py $D $I

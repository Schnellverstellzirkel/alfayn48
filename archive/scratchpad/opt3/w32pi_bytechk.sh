#!/bin/bash
# data agent 2026-11-27 04:30: byte check of FREE_FRONTIER (coordinator 04:15, condition 1) on pass 2's inputs (w32pi/live_it2.bin), on
# every 20th root (279 roots). Three runs: freesolve14 strict (the pass 2 setup), freesolve15 strict without the frontier (must match 14
# line by line, and prints the clean masses), freesolve15 with the frontier (its won, dead, floor and unknown must equal those clean masses).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; O=$S/w32bc; mkdir -p $O
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin RAYON_NUM_THREADS=2
C="FREE_POLICY=$D/live_it2.bin FREE_UNKSTRICT=1 FREE_PI=1 FREE_OPEN0=0.0009765625 CLOS_FLOOR=24 CLOS_SAMPLE=20 FREE_ROUNDS=1 FREE_RMAX=120000000 FREE_LMAX=40000000"
for r in 14 15c 15f; do
  case $r in 14) X="FREE_GAINDUMP=$O/g14.bin FREE_UNKNOWN=$O/u14.bin"; B=repr_freesolve14;; 15c) X="FREE_GAINDUMP=$O/g15c.bin FREE_UNKNOWN=$O/u15c.bin"; B=repr_freesolve15;;
    15f) X="FREE_GAINDUMP=$O/g15f.bin FREE_UNKNOWN=$O/u15f.bin FREE_UNKDEV=$O/d15f.bin FREE_FRONTIER=1"; B=repr_freesolve15;; esac
  echo "== $r"; env $C $X /usr/bin/time -f "%e s %M KB" target/release/$B $S/w32/roots31744.bin 5567 > $O/$r.txt 2>&1; grep -vE "^  round 0 layer" $O/$r.txt | cut -c1-400
done

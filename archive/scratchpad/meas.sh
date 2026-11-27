#!/bin/bash
# meas.sh BIN_DIR TAG WORKLOAD [extra perf events]
# runs one workload pinned on cpus 2,3 with 2 rayon threads under perf stat, output in res/TAG.WORKLOAD.{out,perf}
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
BIN=$1; TAG=$2; W=$3; EV=${4:-cycles:u,instructions:u,cache-misses:u,branch-misses:u}
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=2
case $W in
 w1*) G=${W1GAMES:-64}; export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
     CMD="$BIN/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $G 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin --out $S/res/$TAG.$W.games" ;;
 w2*) CMD="$BIN/minifree 3 ${W2G:-6} 4" ;;
 w3*) CMD="$BIN/tb2 check runs/sxspec/rowtest_g5.txt 0.9" ;;
esac
taskset -c 2,3 perf stat -x, -o $S/res/$TAG.$W.perf -e $EV -- $CMD > $S/res/$TAG.$W.out 2> $S/res/$TAG.$W.err
echo "== $TAG $W rc=$?"; tail -3 $S/res/$TAG.$W.out | cut -c1-400; grep -v '^#' $S/res/$TAG.$W.perf | awk -F, 'NF>2{printf "%s %s (run %s%%)\n",$3,$1,$5}'

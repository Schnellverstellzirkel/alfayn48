#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/home/amipo/workspace/Glass-of-water/g2048/target_opt
while pgrep -f "$S/q5.sh" >/dev/null; do sleep 2; done
echo "### minifree 3 5 4 (the input the profile was trained on)"; date
for v in v0 v3 v3t v2a; do W2G=5 $S/meas.sh $T/$v/release g5.$v w2 | grep -v '^   '; done
echo "### W1 on one thread, one logical cpu (V0, no huge pages)"; date
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=1 G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
taskset -c 2 perf stat -x, -o $S/res/one.v0.w1.perf -e cycles:u,instructions:u,cache-misses:u,branch-misses:u,dTLB-load-misses:u,L1-dcache-load-misses:u -- $T/v0/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin > $S/res/one.v0.w1.out 2>/dev/null
tail -1 $S/res/one.v0.w1.out | cut -c150-400; grep -v '^#' $S/res/one.v0.w1.perf | awk -F, 'NF>2{printf "%s %s (run %s%%)\n",$3,$1,$5}'
date; echo "### q6 done"

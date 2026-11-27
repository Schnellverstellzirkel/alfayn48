#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/home/amipo/workspace/Glass-of-water/g2048/target_opt
while pgrep -f "$S/q4.sh" >/dev/null; do sleep 2; done
EV=cycles:u,instructions:u,cache-misses:u,branch-misses:u,dTLB-load-misses:u
free -g | head -2
echo "### W1 without huge pages (G2048_HUGE=0), interleaved"; date
for r in 1 2 3; do for v in v0 v2a v2b v2 v3 v3t v4a; do G2048_HUGE=0 $S/meas.sh $T/$v/release nh$r.$v w1 $EV | grep -v '^luck'; done; done
echo "### W1 with the default huge page request, V0"; date
for r in 1 2 3; do $S/meas.sh $T/v0/release hp$r.v0 w1 $EV | grep -v '^luck'; done
echo "### smaller tables, V0, no huge pages"; date
G2048_HUGE=0 G2048_LCBITS=12 $S/meas.sh $T/v0/release nh.v0lc12 w1 $EV | grep -v '^luck'
G2048_HUGE=0 G2048_LCBITS=11 $S/meas.sh $T/v0/release nh.v0lc11 w1 $EV | grep -v '^luck'
G2048_HUGE=0 G2048_LCBITS=10 $S/meas.sh $T/v0/release nh.v0lc10 w1 $EV | grep -v '^luck'
G2048_HUGE=0 G2048_TTBITS=10 $S/meas.sh $T/v0/release nh.v0tt10 w1 $EV | grep -v '^luck'
G2048_HUGE=0 G2048_LCBITS=14 $S/meas.sh $T/v0/release nh.v0lc14 w1 $EV | grep -v '^luck'
echo "### huge pages of a default run"
( export RAYON_NUM_THREADS=2 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  taskset -c 2,3 $T/v0/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin > /dev/null 2>&1 &
  P=$!; sleep 10; grep -E 'Rss|AnonHugePages' /proc/$P/smaps_rollup; wait $P )
date; echo "### q5 done"

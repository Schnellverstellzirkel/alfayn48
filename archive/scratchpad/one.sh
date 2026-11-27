#!/bin/bash
# one.sh BIN TAG EVENTS : W1 on one thread on cpu 2 (cpu 3, its sibling, stays idle)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=1 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
taskset -c 2 perf stat -x, -o $S/res/$2.perf -e $3 -- $1/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin > $S/res/$2.out 2>/dev/null
echo "== $2"; grep -v '^#' $S/res/$2.perf | awk -F, 'NF>2{printf "%s %s (run %s%%)\n",$3,$1,$5}'

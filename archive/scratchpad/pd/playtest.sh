#!/bin/bash
# networks agent 2026-11-25: table-free rung 3, f94 against tdlong.bin (backup TD, win scale, tables 6 to 10), paired from f94's arrivals at 30592
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TTBITS=14 G2048_LCBITS=16 RAYON_NUM_THREADS=4
ulimit -n 65536 2>/dev/null
B=$M/bin/luck_v26; R="--plyempty 0:5,1:5,2:5 --cprob 0.05 --fold"
[ -s $S/pd/pool30592.bin ] || $B $M/nets/j11_ema_f94.bin 8x6 800 81001 4 $R --dump 30592 $S/pd/pool30592.bin --out $S/pd/pt_pool.out > $S/pd/pt_pool.log 2>&1
n=$(( $(stat -c %s $S/pd/pool30592.bin) / 8 )); echo "pool: $n boards"
$B $M/nets/j11_ema_f94.bin 8x6 $n 82001 4 $R --pool $S/pd/pool30592.bin --lazy --out $S/pd/pt_A.out > $S/pd/pt_A.log 2>&1
G2048_NETSHARE=0 $B $S/pd/tdlong.bin 8x6 $n 82001 4 $R --pool $S/pd/pool30592.bin --lazy --out $S/pd/pt_B.out > $S/pd/pt_B.log 2>&1
python3 runs/luckfit.py $S/pd/pt_A.out --pair $S/pd/pt_B.out

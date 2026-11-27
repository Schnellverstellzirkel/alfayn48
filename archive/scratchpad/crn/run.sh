#!/bin/bash
# networks agent 2026-11-25 22:40, ideas round BEST (net_crn): forced runner-up against best move under common seeds, 750 f94 arrivals at 30592
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; C=$S/crn
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TTBITS=14 G2048_LCBITS=16 RAYON_NUM_THREADS=4
H=$(python3 -c "import struct,sys; d=open('$S/pd/pool30592.bin','rb').read(); print(' '.join('%x'%struct.unpack_from('<Q',d,8*i)[0] for i in range(len(d)//8)))")
$M/tgt_lean/release/mvals $M/nets/j11_ema_f94.bin 8x6 3 $H > $C/mvals.txt 2>&1 || { echo "mvals failed"; tail -3 $C/mvals.txt; exit 1; }
python3 $C/mkpools.py $C/mvals.txt $C/p1.bin $C/p2.bin $C/meta.txt || exit 1
n=$(( $(stat -c %s $C/p1.bin) / 8 )); B=$M/bin/luck_v26; R="--plyempty 0:5,1:5,2:5 --cprob 0.05 --fold"
$B $M/nets/j11_ema_f94.bin 8x6 $n 83001 4 $R --pool $C/p1.bin --out $C/p1.out > $C/p1.log 2>&1
$B $M/nets/j11_ema_f94.bin 8x6 $n 83001 4 $R --pool $C/p2.bin --out $C/p2.out > $C/p2.log 2>&1
python3 runs/luckfit.py $C/p1.out --pair $C/p2.out | tail -2
python3 $C/bins.py $C/meta.txt $C/p1.out $C/p2.out

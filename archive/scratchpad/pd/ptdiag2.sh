#!/bin/bash
# networks agent 2026-11-25 22:10: the move scores of tdlong and f94 on the last boards of a tdlong 1-ply game that dies
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TTBITS=14 G2048_LCBITS=16 RAYON_NUM_THREADS=1
G2048_NETSHARE=0 $M/bin/luck_v26 $S/pd/tdlong.bin 8x6 1 82001 1 --pool $S/pd/pool30592.bin --lazy --srclog $S/pd/dg2_src.txt --out $S/pd/dg2.out > $S/pd/dg2.log 2>&1
n=$(wc -l < $S/pd/dg2_src.txt); echo "game 0: $n moves logged; $(cut -d' ' -f3,4 $S/pd/dg2.out)"
H=$( (sed -n '60,64p' $S/pd/dg2_src.txt; tail -6 $S/pd/dg2_src.txt) | awk '{print $3}' | tr '\n' ' ')
echo "== tdlong"; G2048_NETSHARE=0 $M/tgt_lean/release/mvals $S/pd/tdlong.bin 8x6 1 $H
echo "== f94"; $M/tgt_lean/release/mvals $M/nets/j11_ema_f94.bin 8x6 1 $H

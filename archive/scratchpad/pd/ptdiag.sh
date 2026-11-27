#!/bin/bash
# networks agent 2026-11-25 21:55: why tdlong.bin loses every game from the pool. 20 pool boards per variant.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TTBITS=14 G2048_LCBITS=16 RAYON_NUM_THREADS=4 G2048_NETSHARE=0
B=$M/bin/luck_v26; P="--pool $S/pd/pool30592.bin --lazy"
run() { tag=$1; shift; "$@" --out $S/pd/dg_$tag.out > $S/pd/dg_$tag.log 2>&1; echo "$tag: wins $(awk '{w+=$1} END{print w}' $S/pd/dg_$tag.out) of $(wc -l < $S/pd/dg_$tag.out) | moves $(awk '{printf "%s ", $3}' $S/pd/dg_$tag.out | cut -c1-120)"; }
echo "A ref: moves $(head -20 $S/pd/pt_A.out | awk '{printf "%s ", $3}' | cut -c1-120)"
run f94lazy $B $M/nets/j11_ema_f94.bin 8x6 20 82001 4 --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold $P
run tdnofold $B $S/pd/tdlong.bin 8x6 20 82001 4 --plyempty 0:5,1:5,2:5 --cprob 0.05 $P
run tdply1 $B $S/pd/tdlong.bin 8x6 20 82001 1 --fold $P
run f94ply1 $B $M/nets/j11_ema_f94.bin 8x6 20 82001 1 --fold $P

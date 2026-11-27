#!/bin/bash
# networks agent 2026-11-25 22:35: the same 750 forced pairs with three more seeds, to read the bottom-half margin (+0.80 +- 0.80 on seed 83001) tighter
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; C=$S/crn
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TTBITS=14 G2048_LCBITS=16 RAYON_NUM_THREADS=4
n=$(( $(stat -c %s $C/p1.bin) / 8 )); B=$M/bin/luck_v26; R="--plyempty 0:5,1:5,2:5 --cprob 0.05 --fold"
for sd in 84001 85001 86001; do for a in 1 2; do
  $B $M/nets/j11_ema_f94.bin 8x6 $n $sd 4 $R --pool $C/p$a.bin --out $C/p${a}_$sd.out > $C/p${a}_$sd.log 2>&1; done
  echo "seed $sd:"; python3 $C/bins.py $C/meta.txt $C/p1_$sd.out $C/p2_$sd.out; done
cat $C/p1.out $C/p1_84001.out $C/p1_85001.out $C/p1_86001.out > $C/p1_all.out; cat $C/p2.out $C/p2_84001.out $C/p2_85001.out $C/p2_86001.out > $C/p2_all.out
cat $C/meta.txt $C/meta.txt $C/meta.txt $C/meta.txt > $C/meta_all.txt
echo "four seeds:"; python3 $C/bins.py $C/meta_all.txt $C/p1_all.out $C/p2_all.out

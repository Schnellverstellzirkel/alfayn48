#!/bin/bash
# light jobs (about 1 GB each), in sequence, low priority
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math
nice -n 15 target/release/resid $M/combo_w64b.bin 8x6 300 777 3 > eval/resid_3ply.txt 2> eval/resid_3ply.err
echo "resid3 done $(date)" >> eval/light_1110.log
nice -n 15 target/release/ladder $M/combo_w64b.bin 8x6 1000 424242 3 > eval/ladder_3ply.txt 2> eval/ladder_3ply.err
echo "ladder3 done $(date)" >> eval/light_1110.log
cd $M/solver
for k in 1 2 3 4; do LAB_SEED=$k LAB_SAVE=lab/ens/w$k.bin nice -n 15 target/release/lab 012345,012346 td 500000 0.1 2 > lab/ens/run$k.log 2>&1; done
nice -n 15 target/release/lab 012345,012346 avg lab/ens/w1.bin lab/ens/w2.bin lab/ens/w3.bin lab/ens/w4.bin > lab/ens/avg.log 2>&1
echo "ens done $(date)" >> /home/amipo/workspace/Glass-of-water/g2048/eval/light_1110.log

#!/bin/bash
# runs/score3.sh WEIGHTS TAG [GAMES]: a network at the depth that is played. 3-ply from the 13,969 boards at the first
# 16384 (seed 7, the games of eval/luck_j11f94_pool3_s7.txt, f94 67.10%), luck-adjusted with the band weights of that
# run, then the agreement of the direct values with the search (src/bin/resid.rs) on two bands of the middle game
# (f94: off-path rms 89,134 and 73,335). One line in eval/score3.txt. Table rule from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; W=$1; TAG=$2; G=${3:-1024}
target/release/luck "$W" 8x6 $G 7 3 --pool $M/pools/combo_w64b_16384.bin --out eval/luck_${TAG}_pool3.txt > /dev/null 2>&1 || exit 1
L=$(python3 runs/luckfit.py eval/luck_${TAG}_pool3.txt --fit eval/luck_j11f94_pool3_s7.txt --line | cut -c1-60)
R1=$(target/release/resid "$W" 8x6 $M/pools/trace_f94_3ply_16384.bin 3000 20480 24576 2>/dev/null | tail -n 1 | sed 's/.*direct minus 3-ply value: //' | cut -c1-90)
R2=$(target/release/resid "$W" 8x6 $M/pools/trace_f94_3ply_16384.bin 3000 26624 28672 2>/dev/null | tail -n 1 | sed 's/.*off the path/off the path/' | cut -c1-40)
echo "$TAG | 3-ply from the first 16384, $G games | $L | 20480-24576: $R1 | 26624-28672: $R2" >> eval/score3.txt
tail -n 1 eval/score3.txt

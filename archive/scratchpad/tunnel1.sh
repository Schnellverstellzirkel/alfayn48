#!/bin/bash
# wind tunnel batch 1: layouts of four and of three large tiles on the 3 by 4 board
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
export RAYON_NUM_THREADS=1; T="taskset -c 1 target/release/mini"
echo "== four fixed tiles 1024 512 256 128, goal second 128 next to the 128 (one placement each)"
for P in "0:10,1:9,2:8,3:7" "0:10,1:9,8:8,9:7" "0:10,1:9,9:8,8:7" "0:10,1:9,4:8,5:7" "0:10,1:9,5:8,4:7" "0:10,1:9,3:8,2:7" "0:10,1:9,11:8,10:7" "0:10,1:9,10:8,11:7" "0:10,4:9,8:8,9:7" "0:10,4:9,1:8,5:7" "0:10,1:9,8:8,4:7" "0:10,1:9,6:8,7:7" "0:10,1:9,6:8,2:7" "0:10,3:9,8:8,11:7"; do $T 3 7 0.9 $P | tail -1; done
echo "== four tiles, 1024 512 fixed in the corner, the pair 256 128 free among seven layouts"
$T 3 7 0.9 "0:10,1:9,2:8,3:7" "0:10,1:9,8:8,9:7" "0:10,1:9,9:8,8:7" "0:10,1:9,4:8,5:7" "0:10,1:9,11:8,10:7" "0:10,1:9,6:8,7:7" "0:10,1:9,6:8,2:7"
echo "== three fixed tiles 1024 512 256, goal second 256 next to the 256 (one placement each)"
for P in "0:10,1:9,3:8" "0:10,1:9,8:8" "0:10,1:9,11:8" "0:10,1:9,9:8" "0:10,1:9,7:8" "0:10,1:9,10:8"; do $T 3 8 0.9 $P | tail -1; done
echo "done"

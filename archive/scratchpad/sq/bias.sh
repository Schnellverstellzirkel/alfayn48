#!/bin/bash
# is the shifted player's loss the shift's mean error or its scatter? G=5 over exact G=4, single shift, 2-ply, k = 4 and k = 3.
# MINI_DEBIAS: bias = exact + mean error by (j, c); noise = image - that mean; transfer = image - the mean measured at G=4 against G=3.
# Then MINI_MIXSTAT with the leaf-level shifted share per move (the leaves each move's 2-ply value is read from).
D=/mnt/steamlibrary/g2048math/lab_dump; M=/mnt/steamlibrary/g2048math/tgt_lean/release/minitail; S=$(dirname $0)
P3=""; P4=""; P5=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
export RAYON_NUM_THREADS=2 MINI_GOALCELL=7
for i in $(seq 180); do grep -a -q MINI_ASTAR $M && break; sleep 10; done; grep -a -q MINI_ASTAR $M || { echo "binary lacks MINI_ASTAR, stop"; exit 1; }
MINI_DUMP=$D/row1_g3b.bin $M 4 3 1 $P3 > /dev/null; MINI_DUMP=$D/row1_g4b.bin $M 4 4 1 $P4 > /dev/null
run() { echo "== $1"; shift; env "$@" MINI_PLAY=0 MINI_PLY=2 MINI_SHIFTREF=$D/row1_g4b.bin $M 4 5 1 $P5 > $S/bias_last.txt 2>&1; echo "exit $?"; grep "^play\|^mixstat\|^debias\|^astar" $S/bias_last.txt; grep -i "panic\|error" $S/bias_last.txt | head -3; }
run "every gap shifted, the a* ladder (value-equal, move-safe, a*-safe)" MINI_ASTAR=0.001,0.01
for k in 3 4; do run "k $k, mixstat with the leaf share" MINI_GAPK=$k MINI_MIXSTAT=1; done
for mode in bias noise; do run "k 3, debias $mode" MINI_GAPK=3 MINI_DEBIAS=$mode; done
rm -f $D/row1_g3b.bin $D/row1_g4b.bin

#!/bin/bash
# the pair of full readings on seed 78 in stages: the games to the 16384 once (the two tables share every stage before it), then each table from the same arrival boards with the same seeds
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
bash runs/speed_split_rails.sh target/release/rails $S/sp78_a 500 78 "e14:1" none "--v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13,14,15 --lsums 6144,7168,10240,11776,12288,13824,14336,14592,15360,15616,15872,16128,16256,16384,20480,23552,24576,25088,26624,28160,28672,28928,29696,30464,30720,30848,31232,31744,31872,32128,32256,32512,32704,32768 --llayout /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_e40.txt --ltab $S/td/e40_f.bin --ahead 6 --pcut 1e-2" > $S/sp78_a.log 2>&1
n=$(( $(stat -c %s $S/sp78_a/stage1.arr) / 8 ))
echo "arrivals at the 16384: $n of 500" >> $S/sp78_a.log

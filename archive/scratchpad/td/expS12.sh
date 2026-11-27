#!/bin/bash
# expS12.sh GAMES ROUNDS: twelve stages: the nine of the table by tile sum, and the last one cut again at the tile sums 32256, 32512, 32768 (the cuts of the big network), each with its own L5 and P5 tables.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
target/release/tdlines $S/td/g12.bin $1 102 --shapes lines,squares,L,T,S --stages 11,12,13,14 --sums 24576,28672,30720,31744,32256,32512,32768 --big L5@3,P5@3,L5@4,P5@4,L5@5,P5@5,L5@6,P5@6,L5@7,P5@7,L5@8,P5@8,L5@9,P5@9,L5@10,P5@10,L5@11,P5@11 --layout $S/td/layout_g12.txt --load $S/td/g12_raw.bin --freeze 4 --restart 1.0 --pool $S/td/pool_late16b.bin --pstages 0,0,0,0,1 --rounds $2 --report 500000 --eval 400 --ahead 2 --evalpool $S/dump_v30_a4_min13.bin --evalmin 14

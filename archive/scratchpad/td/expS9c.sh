#!/bin/bash
# expS9.sh GAMES ROUNDS: nine stages (under 2048, 2048, 4096, 8192, 16384, then the tile sums 24576, 28672, 30720, 31744), every stage from the 8192 on with its own L5 and P5 tables.
# Start: the five-stage table, its fifth stage copied into the four new ones. The stages from the 16384 on learn, every game from a board with a 16384 (pool balanced over the
# five bands of tile sum; rule players' boards first, the network's to fill), 1-ply learning. Reading: two tiles ahead, 400 games from the four-tile dump's boards with a 16384.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
target/release/tdlines $S/td/g9c.bin $1 100 --shapes lines,squares,L,T,S --stages 11,12,13,14 --sums 24576,28672,30720,31744 --big L5@3,P5@3,L5@4,P5@4,L5@5,P5@5,L5@6,P5@6,L5@7,P5@7,L5@8,P5@8 --layout $S/td/layout_g9.txt --load $S/td/g9c_raw.bin --freeze 4 --restart 1.0 --pool $S/td/pool_late16.bin --pstages 0,0,0,0,1 --rounds $2 --report 500000 --eval 400 --ahead 2 --evalpool $S/dump_v30_a4_min13.bin --evalmin 14

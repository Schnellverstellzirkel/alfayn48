#!/bin/bash
# only the last stage learns (the tables of the stages before the 8192 are those of round 2 and are frozen): every game starts from a board with an 8192 or a 16384, 1-ply learning, 3 rounds of 100,000 games, the reading at two tiles ahead after each
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
target/release/tdlines $S/td/f5.bin 300000 82 --shapes lines,squares,L,T,S --stages 11,12,13 --load $S/td/all5_s4_r2_raw.bin --freeze 3 --restart 1.0 --pool $S/td/pool_rule.bin --pstages 0,0,0,1,1 --rounds 3 --report 100000 --eval 400 --ahead 2 --evalsums

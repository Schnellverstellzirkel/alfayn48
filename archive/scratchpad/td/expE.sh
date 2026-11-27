#!/bin/bash
# five shapes, four stages, 1-ply learning, restarts in 60% of the games, 73% of them from boards with an 8192 or a 16384 (the rule player's boards), 4 rounds of 150,000 games, the reading at two tiles ahead after each
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
target/release/tdlines $S/td/e5.bin 600000 81 --shapes lines,squares,L,T,S --stages 11,12,13 --restart 0.6 --pool $S/td/pool_rule.bin --pstages 1,1,1,4,4 --rounds 4 --report 150000 --eval 400 --ahead 2 --evalsums

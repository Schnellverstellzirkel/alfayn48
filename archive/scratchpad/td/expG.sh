#!/bin/bash
# expG.sh TAG [--big ...]: the round-2 table of experiment E, the stages before the 8192 frozen, every learning game from a rule player's board with an 8192 or a 16384 (1-ply learning),
# 3 rounds of 100,000 games, the reading at two tiles ahead on 400 games after each. With --big the last stage also reads 5-cell shapes (their tables start at zero).
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=$1; shift
target/release/tdlines $S/td/g_$T.bin 300000 91 --shapes lines,squares,L,T,S --stages 11,12,13 --load $S/td/e5_r2_raw.bin --freeze 3 --restart 1.0 --pool $S/td/pool_rule.bin --pstages 0,0,0,1,1 --rounds 3 --report 100000 --eval 400 --ahead 2 --evalsums "$@"

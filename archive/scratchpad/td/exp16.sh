#!/bin/bash
# exp16.sh: a stage of its own for the boards with a 16384. From the round-1 table with L5 and P5: five stages (under 2048, 2048, 4096, 8192, 16384 and above), the fifth
# starts as a copy of the fourth (4-cell tables, L5 and P5); only the fifth stage learns, every game from a rule player's board with a 16384, 1-ply learning,
# 3 rounds of 100,000 games, the reading at two tiles ahead on 400 games after each
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
target/release/tdlines $S/td/g5st.bin 300000 97 --shapes lines,squares,L,T,S --stages 11,12,13,14 --big L5@3,P5@3,L5@4,P5@4 --layout $S/td/layout_g5st.txt --load $S/td/g5st_raw.bin --only 4 --restart 1.0 --pool $S/td/pool_rule.bin --pstages 0,0,0,0,1 --rounds 3 --report 100000 --eval 400 --ahead 2 --evalsums

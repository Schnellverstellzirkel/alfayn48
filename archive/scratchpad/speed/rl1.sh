#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_rluck1; O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rl
VB="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/g_big_r1.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt"
/usr/bin/time -f "%U CPU s" $R 240 21 $VB --ahead 3 --no4 2 --gamelist $O/big_a3.list --gluck2 > $O/big_a3.out 2> $O/big_a3.err
/usr/bin/time -f "%U CPU s" $R 400 22 --v 30 --ahead 6 --pcut 1e-2 --gamelist $O/v30_p2.list --gluck2 > $O/v30_p2.out 2> $O/v30_p2.err

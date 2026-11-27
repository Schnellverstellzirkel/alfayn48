#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_rluck2; O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rl
VB="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/g_big_r1.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt --ahead 3 --no4 2 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14"
/usr/bin/time -f "%U CPU s" $R 200 77 $VB --lwin 15 --gamelist $O/p14_full.list > $O/p14_full.out 2> $O/p14_full.err
/usr/bin/time -f "%U CPU s" $R 200 77 $VB --stopat 15 --gamelist $O/p14_stop.list --gluck2 > $O/p14_stop.out 2> $O/p14_stop.err
/usr/bin/time -f "%U CPU s" $R 200 77 $VB --stopsum 24576 --arrivals $O/p14_A.arr --gamelist $O/p14_A.list > $O/p14_A.out 2> $O/p14_A.err
n=$(( $(stat -c %s $O/p14_A.arr) / 8 ))
VC="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/g_big_r1.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt --ahead 3 --no4 2 --pool $O/p14_A.arr"
/usr/bin/time -f "%U CPU s" $R $(( 4 * n )) 78 $VC --poolrep 4 --stopat 15 --gamelist $O/p14_B.list > $O/p14_B.out 2> $O/p14_B.err

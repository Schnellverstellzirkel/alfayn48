#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_p14_g5st.log ]; do sleep 20; done
runs/qrun.sh net 2 3 -- bash $S/td/expS9.sh 0 1 > $S/td/expS9_base.log 2>&1
cp $S/td/g9.bin $S/td/g9_start.bin
runs/qrun.sh net 2 3 -- bash $S/td/expS9.sh 300000 3 > $S/td/expS9.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rdp.sh p14_gbig_r1 500 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt --ltab $S/td/g_big.bin.r1 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14 > $S/td/rdp_p14_gbig_r1.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rdp.sh pool_gbig_r1 1000 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt --ltab $S/td/g_big.bin.r1 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 13 --poolmax 13 > $S/td/rdp_pool_gbig_r1.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rdp.sh pool_e5_r2 1000 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13 --ltab $S/td/e5.bin.r2 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 13 --poolmax 13 > $S/td/rdp_pool_e5_r2.log 2>&1

#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/expG_big.log ]; do sleep 20; done
runs/qrun.sh net 1 2 -- runs/speed_check_tdbig.sh $S/td/tdlines_pre_big $S/td/tdlines_bigband target/release/shapecheck $S/td/g_big.bin.r1 eval/tdlines_layout_big.txt > $S/td/check_tdbig.log 2>&1
if grep -q "^ALL SAME" $S/td/check_tdbig.log; then cp $S/td/tdlines_bigband target/release/tdlines.tmp && mv target/release/tdlines.tmp target/release/tdlines; echo "installed" >> $S/td/check_tdbig.log; fi
runs/qrun.sh net 2 2 -- bash $S/td/expG.sh base > $S/td/expG_base.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh pool_gbig_r1_a3 1000 77 3 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt --ltab $S/td/g_big.bin.r1 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 13 --poolmax 13 > $S/td/rd_pool_gbig_r1_a3.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh pool_e5_r2_a3 1000 77 3 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13 --ltab $S/td/e5.bin.r2 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 13 --poolmax 13 > $S/td/rd_pool_e5_r2_a3.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rdp.sh pool_gbig_r1 1000 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt --ltab $S/td/g_big.bin.r1 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 13 --poolmax 13 > $S/td/rdp_pool_gbig_r1.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rdp.sh pool_e5_r2 1000 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13 --ltab $S/td/e5.bin.r2 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 13 --poolmax 13 > $S/td/rdp_pool_e5_r2.log 2>&1

#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_p14_g9_800k.log ]; do sleep 20; done
runs/qrun.sh net 2 1 -- bash $S/td/rdq.sh p14_g9_800k 300 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13,14 --lsums 24576,28672,30720,31744 --llayout /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_g9.txt --stopat 15 --ltab $S/td/g9_800k.bin --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14 > $S/td/rdq_p14_g9_800k.log 2>&1
runs/qrun.sh net 2 2 -- bash $S/td/fitd.sh rule 4 $S/td/lab_rule.bin > $S/td/fitd_rule.log 2>&1
runs/qrun.sh net 2 1 -- bash $S/td/rdp.sh p14_fitd 500 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13,14 --lsums 24576,28672,30720,31744 --llayout /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_g9.txt --stopat 15 --ltab $S/td/fitd_rule.bin --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14 > $S/td/rdp_p14_fitd.log 2>&1

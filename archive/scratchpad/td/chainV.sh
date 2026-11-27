#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 2 1 -- bash $S/td/rdp.sh p14_g12_r6 500 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13,14 --lsums 24576,28672,30720,31744,32256,32512,32768 --llayout /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_g12.txt --stopat 15 --ltab $S/td/ev_g12_r6.bin --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14 > $S/td/rdp_p14_g12_r6.log 2>&1

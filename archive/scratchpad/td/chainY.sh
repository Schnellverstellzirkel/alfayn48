#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_p14_e16_r5.log ]; do sleep 20; done
runs/qrun.sh net 4 1 -- bash $S/td/rdp.sh full_e16_r6 500 77 --v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13,14 --lsums 10240,12288,14336,15360,24576,28672,30720,31744,32256,32512,32768 --llayout /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_e16.txt --stopat 15 --ltab $S/td/e16_r6_f.bin > $S/td/rdp_full_e16_r6.log 2>&1

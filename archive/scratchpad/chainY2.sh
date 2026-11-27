#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 2 3 -- bash $S/split78.sh
runs/qrun.sh net 2 5 -- bash $S/split78b.sh rect "--v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13,14,15 --lsums 6144,7168,10240,11776,12288,13824,14336,14592,15360,15616,15872,16128,16256,16384,20480,23552,24576,25088,26624,28160,28672,28928,29696,30464,30720,30848,31232,31744,31872,32128,32256,32512,32704,32768 --llayout /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_e40r.txt --ltab $S/td/e40r2_avg_f.bin" &
until [ -s $S/td/rdp_p14_e40r2_avg.log ]; do sleep 20; done
runs/qrun.sh net 2 3 -- bash $S/split78b.sh plain "--v 31 --lshapes lines,squares,L,T,S --lstages 11,12,13,14,15 --lsums 6144,7168,10240,11776,12288,13824,14336,14592,15360,15616,15872,16128,16256,16384,20480,23552,24576,25088,26624,28160,28672,28928,29696,30464,30720,30848,31232,31744,31872,32128,32256,32512,32704,32768 --llayout /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_e40.txt --ltab $S/td/e40_f.bin"
wait

#!/bin/bash
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
cd /home/amipo/workspace/Glass-of-water/g2048
for i in 1 2 3 4 5 6 7 8; do for v in v15dbg v17; do LUCK=$N/luck_$v PLY=4 TMO=90 $N/deep4.sh g23${v}_$i 64 3 $D --gpuflight 256; done; done

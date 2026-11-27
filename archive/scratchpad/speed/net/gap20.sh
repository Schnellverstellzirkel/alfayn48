#!/bin/bash
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
cd /home/amipo/workspace/Glass-of-water/g2048
echo "gpucprob v16 start $(date +%T)" >> $N/check20.log
timeout -s INT 300 runs/speed_check_gpucprob.sh $N/luck_v16 >> $N/check20.log 2>&1; echo "gpucprob exit $? at $(date +%T)" >> $N/check20.log
for v in v15 v16 v16 v15 v15 v16; do case $v in v15) L=target_speed/release/luck;; v16) L=$N/luck_v16;; esac
  LUCK=$L PLY=4 TMO=90 $N/deep4.sh g20${v}_$RANDOM 64 3 $D --gpuflight 256; done

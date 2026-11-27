#!/bin/bash
# gap17.sh: card-side step timing (G2048_GPUPROF=2) on rung 3 at --cprob 0.05, 64 games, against v10 plain, order v10 ev ev v10
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
for v in v10 ev ev v10; do case $v in v10) L=/home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck; E=;; ev) L=$N/luck_evprof; E="G2048_GPUPROF=2";; esac
  env $E LUCK=$L PLY=4 TMO=80 $N/deep4.sh g17${v}_$RANDOM 64 3 $D --gpuflight 256; done

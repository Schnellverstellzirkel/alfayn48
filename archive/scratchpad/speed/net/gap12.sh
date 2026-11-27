#!/bin/bash
# gap12.sh END_HHMMSS: the flight live (v7) against v10 (bucket order by cells 4 to 7), rung 3 at --cprob 0.05, 64 games, 2 cores,
# in the order v7 v10 v10 v7, bytes against 820d5be8bd6d; then v10 with the profile
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
for v in v7 v10 v10 v7 v10p; do l=$(left); [ $l -lt 50 ] && { echo "gap12: skipped $v ($l s left)" >> $N/deep.log; continue; }
  case $v in v7) B=/home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck; E=;; v10) B=$N/luck_v10; E=;; v10p) B=$N/luck_v10; E="G2048_GPUPROF=1";; esac
  env $E LUCK=$B PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh ${v}_$RANDOM 64 3 $D --gpuflight 256
done

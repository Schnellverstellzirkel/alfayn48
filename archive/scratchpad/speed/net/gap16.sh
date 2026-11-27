#!/bin/bash
# gap16.sh END_HHMMSS: v10 (live target_speed) against v12 with G2048_WORKNICE=5, with G2048_POLLN=20000, and with both;
# rung 3 at --cprob 0.05, 64 games, 2 cores, order v10 nice poll both both poll nice v10; bytes against 820d5be8bd6d
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
for v in v10 nice poll both both poll nice v10; do l=$(left); [ $l -lt 50 ] && { echo "gap16: skipped $v ($l s left)" >> $N/deep.log; continue; }
  case $v in v10) L=/home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck; E=;; nice) L=$N/luck_v12; E="G2048_WORKNICE=5";;
    poll) L=$N/luck_v12; E="G2048_POLLN=20000";; both) L=$N/luck_v12; E="G2048_WORKNICE=5 G2048_POLLN=20000";; esac
  env $E LUCK=$L PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh g16${v}_$RANDOM 64 3 $D --gpuflight 256
done

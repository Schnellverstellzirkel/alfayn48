#!/bin/bash
# gap19.sh END_HHMMSS: checks of v15 (v14 + the compact insert): runs/speed_check_gpucprob.sh, the full player (speed_check_luck.sh,
# 32 games, CPU path against the flight); then v10 (live) against v15, order v15 v10 v10 v15, rung 3 at --cprob 0.05, 64 games
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
cd /home/amipo/workspace/Glass-of-water/g2048; B=$N/luck_v15
echo "gpucprob start $(date +%T), $(left) s left" >> $N/check19.log
timeout -s INT $(left) runs/speed_check_gpucprob.sh $B >> $N/check19.log 2>&1; echo "gpucprob exit $? at $(date +%T)" >> $N/check19.log
l=$(left)
if [ $l -lt 300 ]; then echo "full player skipped ($l s left)" >> $N/check19.log
else timeout -s INT $l runs/speed_check_luck.sh $B $B 32 256 gpuflight >> $N/check19.log 2>&1; echo "full player exit $? at $(date +%T)" >> $N/check19.log; fi
for v in v15 v10 v10 v15; do l=$(left); [ $l -lt 50 ] && { echo "gap19: skipped $v ($l s left)" >> $N/deep.log; continue; }
  case $v in v10) L=/home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck;; v15) L=$B;; esac
  LUCK=$L PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh g19${v}_$RANDOM 64 3 $D --gpuflight 256
done

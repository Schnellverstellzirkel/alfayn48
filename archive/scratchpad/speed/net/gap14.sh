#!/bin/bash
# gap14.sh END_HHMMSS: the checks of flight v10 after the swap (02:26): runs/speed_check_gpucprob.sh on the new target_speed luck,
# then the full player (runs/speed_check_luck.sh, CPU path against the flight, 32 games); then flight v10 (the live build) against
# v11 (page-locked host buffers), rung 3 at --cprob 0.05, 64 games, order v10 v11 v11 v10, then v11 with the profile
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
cd /home/amipo/workspace/Glass-of-water/g2048; B=target_speed/release/luck
echo "gpucprob start $(date +%T), $(left) s left" >> $N/check14.log
timeout -s INT $(left) runs/speed_check_gpucprob.sh $B >> $N/check14.log 2>&1; echo "gpucprob exit $? at $(date +%T)" >> $N/check14.log
l=$(left)
if [ $l -lt 120 ]; then echo "full player skipped ($l s left)" >> $N/check14.log
else timeout -s INT $l runs/speed_check_luck.sh $B $B 32 256 gpuflight >> $N/check14.log 2>&1; echo "full player exit $? at $(date +%T)" >> $N/check14.log; fi
D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
for v in v10 v11 v11 v10 v11p; do l=$(left); [ $l -lt 50 ] && { echo "gap14: skipped $v ($l s left)" >> $N/deep.log; continue; }
  case $v in v10) L=/home/amipo/workspace/Glass-of-water/g2048/$B; E=;; v11) L=$N/luck_v11; E=;; v11p) L=$N/luck_v11; E="G2048_GPUPROF=1";; esac
  env $E LUCK=$L PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh ${v}_$RANDOM 64 3 $D --gpuflight 256
done

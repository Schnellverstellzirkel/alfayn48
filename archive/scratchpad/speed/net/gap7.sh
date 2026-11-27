#!/bin/bash
# gap7.sh END_HHMMSS: (1) values of depth-1 nodes reused across the moves of a game (v8), (2) games per hour of the flight alone
# against the flight plus CPU games on the same two cores. Rung 3 at --cprob 0.05, games from the 16384 pool.
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
step() { need=$1; shift; l=$(left); if [ $l -lt $need ]; then echo "skipped ($l s left, needs $need): $*" >> $N/gap7.log; return 1; fi; return 0; }
t() { l=$(left); echo $(( l < $1 ? l : $1 )); }
step 60 a && LUCK=$N/luck_v8 PLY=4 TMO=$(t 75) $N/deep4.sh v8_keep2k 64 3 $D --gpuflight 256
step 60 b && G2048_T1KEEP=65536 LUCK=$N/luck_v8 PLY=4 TMO=$(t 75) $N/deep4.sh v8_keep64k 64 3 $D --gpuflight 256
step 60 c && LUCK=$N/luck_v7b PLY=4 TMO=$(t 75) $N/deep4.sh fl_alone 64 3 $D --gpuflight 256
step 90 d && { LUCK=$N/luck_v7b PLY=4 TMO=$(t 90) $N/deep4.sh fl_with_cpu 64 3 $D --gpuflight 256 &
  RAYON_NUM_THREADS=2 LUCK="nice -n 19 $N/luck_v7b" PLY=4 TMO=$(t 90) $N/deep4.sh cpu_beside 4 5 $D --fold & wait; }
step 60 e && G2048_T1KEEP=65536 LUCK=$N/luck_v8 PLY=4 TMO=$(t 75) $N/deep4.sh v8_keep64k_b 64 3 $D --gpuflight 256
step 60 f && LUCK=$N/luck_v8 PLY=4 TMO=$(t 75) $N/deep4.sh v8_keep2k_b 64 3 $D --gpuflight 256

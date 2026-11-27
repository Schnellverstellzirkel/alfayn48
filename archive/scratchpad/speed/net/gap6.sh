#!/bin/bash
# gap6.sh END_HHMMSS: rung 3 at --cprob 0.05 (64 games): the counting profile, then v6, v5, v7 with the driver blocking, v7 yielding, twice in turn
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
step() { need=$1; shift; l=$(left); if [ $l -lt $need ]; then echo "skipped ($l s left, needs $need): $*" >> $N/gap6.log; return 1; fi; return 0; }
t() { l=$(left); echo $(( l < $1 ? l : $1 )); }
step 100 p && G2048_GPUPROF=1 LUCK=$N/luck_v6p PLY=4 TMO=$(t 120) $N/deep4.sh v6p_r3prof 64 3 $D --gpuflight 256
for r in 1 2; do
  step 60 a$r && LUCK=$N/luck_v6 PLY=4 TMO=$(t 75) $N/deep4.sh v6_r3_$r 64 3 $D --gpuflight 256
  step 60 b$r && LUCK=$N/luck_share5 PLY=4 TMO=$(t 75) $N/deep4.sh v5_r3_$r 64 3 $D --gpuflight 256
  step 60 c$r && G2048_CUSCHED=block LUCK=$N/luck_v7 PLY=4 TMO=$(t 75) $N/deep4.sh v7b_r3_$r 64 3 $D --gpuflight 256
  step 60 d$r && G2048_CUSCHED=yield LUCK=$N/luck_v7 PLY=4 TMO=$(t 75) $N/deep4.sh v7y_r3_$r 64 3 $D --gpuflight 256
done

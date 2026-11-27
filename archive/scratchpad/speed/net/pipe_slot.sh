#!/bin/bash
# pipe_slot.sh UNTIL_EPOCH: v20 (live) against v22 (two groups per worker), rung 3 at --cprob 0.05, 256 games of the pool, seed 3, alternated; also G2048_PIPE=3
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; END=$1
left() { echo $(( END - $(date +%s) )); }
D="--plyempty 0:5,1:5,2:5 --cprob 0.05 --gpuflight 256"
# first the full player on the card against the CPU reference prof1.out (32 games), the check for going live
M=/mnt/steamlibrary/g2048math
( cd /home/amipo/workspace/Glass-of-water/g2048; PLAYER_BIN=$N/luck_v22b /usr/bin/time -f "v22 card full player: %e s wall" bash runs/player.sh 32 31 $N/v22card.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 2>&1 | grep -E "wall|panicked" )
cmp $N/prof1.out $N/v22card.out && echo "v22 card full player: same bytes as prof1.out" || echo "v22 card full player: DIFFERENT"
for spec in v20a:/mnt/steamlibrary/g2048math/bin/luck_v20:2 v22a:$N/luck_v22b:2 v22b:$N/luck_v22b:2 v20b:/mnt/steamlibrary/g2048math/bin/luck_v20:2 v22p3:$N/luck_v22b:3; do
  IFS=: read T B P <<< "$spec"; l=$(left); [ $l -lt 130 ] && { echo "$T skipped: $l s left"; continue; }
  G2048_PIPE=$P LUCK=$B PLY=4 TMO=$(( l - 10 )) $N/deep4.sh pp_$T 256 3 $D
  echo "$T: $(tail -1 $N/throttle.log | cut -d'|' -f1-3)"; grep -h "server busy\|GPU busy" $N/pp_$T.log 2>/dev/null | sed 's/.*requests to the GPU/requests/' | cut -c1-150
done
md5sum $N/pp_*.out | cut -c1-12 | sort | uniq -c

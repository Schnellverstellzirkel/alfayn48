#!/bin/bash
# umply_pair.sh UNTIL_EPOCH: paired win rate and games/s of a shallower masked-table search (G2048_UMPLY=4 and 3, with G2048_UMFORCED=1)
# against the pinned luck_v22p, whole player at rung 4 (runs/player.conf), 1,000 games of the 28672 pool, seed 11, on the card
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
cd /home/amipo/workspace/Glass-of-water/g2048
left() { echo $(( END - $(date +%s) )); }
for spec in base:0:0:$M/bin/luck_v22p u4:1:4:$N/luck_umf3 u3:1:3:$N/luck_umf3; do IFS=: read T F K B <<< "$spec"; l=$(left); [ $l -lt 300 ] && { echo "$T skipped: $l s left"; continue; }
  if [ $K = 0 ]; then unset G2048_UMPLY; else export G2048_UMPLY=$K; fi
  G2048_UMFORCED=$F PLAYER_BIN=$B timeout $(( l - 5 )) /usr/bin/time -f "$T (UMFORCED=$F UMPLY=$K, $(basename $B)): %e s wall, %U s user" bash runs/player.sh 1000 11 $N/upair_$T.out $M/pools/entry_28672.bin 2>&1 | grep -E "wall|panicked"
  grep -h "server busy\|UMFORCED:" $N/upair_$T.log | sed 's/.*requests to the GPU/requests/' | cut -c1-160; done
for T in u4 u3; do echo "== base against $T"; python3 runs/luckfit.py $N/upair_base.out --pair $N/upair_$T.out --both 2>&1 | tail -6; done

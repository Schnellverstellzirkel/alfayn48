#!/bin/bash
# umf_slot.sh UNTIL_EPOCH: G2048_UMFORCED=1 (skip the search on masked-table boards with one allowed legal move) against off and against
# the pinned luck_v22p, on the card, whole player at rung 4 (runs/player.conf), 100 games of the 16384 pool, seed 7
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
cd /home/amipo/workspace/Glass-of-water/g2048
left() { echo $(( END - $(date +%s) )); }
for spec in ref:0:$M/bin/luck_v22p on1:1:$N/luck_umf2 off1:0:$N/luck_umf2 on2:1:$N/luck_umf2; do IFS=: read T F B <<< "$spec"; l=$(left); [ $l -lt 95 ] && { echo "$T skipped: $l s left"; continue; }
  G2048_UMFORCED=$F PLAYER_BIN=$B timeout $(( l - 5 )) /usr/bin/time -f "$T (UMFORCED=$F, $(basename $B)): %e s wall, %U s user" bash runs/player.sh 100 7 $N/umf_$T.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked"
  grep -h "server busy\|UMFORCED:" $N/umf_$T.log | sed 's/.*requests to the GPU/requests/' | cut -c1-160; done
md5sum $N/umf_*.out | cut -c1-12 | sort | uniq -c
for T in on1 off1 on2; do cmp -s $N/umf_ref.out $N/umf_$T.out && echo "$T: same bytes as luck_v22p" || echo "$T: DIFFERENT from luck_v22p"; done

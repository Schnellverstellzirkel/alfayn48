#!/bin/bash
# r4slot.sh UNTIL_EPOCH: on the card, luck_v23 whole player at rung 4 (runs/player.conf): (1) 32 games, seed 31, against the CPU reference r4cpu.out;
# (2) 100 games of the 16384 pool, seed 7, G2048_PIPE=1 (the old loop) against 2, alternated, wall time and the server busy line
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
cd /home/amipo/workspace/Glass-of-water/g2048
left() { echo $(( END - $(date +%s) )); }
PLAYER_BIN=$N/luck_v23 /usr/bin/time -f "r4 card: %e s wall" bash runs/player.sh 32 31 $N/r4card.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked"
[ -f $N/r4cpu.out ] && { cmp $N/r4cpu.out $N/r4card.out && echo "r4 card: same bytes as the CPU path" || echo "r4 card: DIFFERENT"; }
for spec in p1a:1 p2a:2 p2b:2 p1b:1; do IFS=: read T P <<< "$spec"; l=$(left); [ $l -lt 110 ] && { echo "$T skipped: $l s left"; continue; }
  G2048_PIPE=$P PLAYER_BIN=$N/luck_v23 timeout $(( l - 5 )) /usr/bin/time -f "$T (pipe $P): %e s wall, %U s user" bash runs/player.sh 100 7 $N/r4_$T.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked"
  grep -h "busy" $N/r4_$T.log 2>/dev/null | sed 's/.*requests to the GPU/requests/' | cut -c1-140; done
md5sum $N/r4_p*.out | cut -c1-12 | sort | uniq -c

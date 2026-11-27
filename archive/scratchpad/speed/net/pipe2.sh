#!/bin/bash
# pipe2.sh UNTIL_EPOCH (architecture agent, 2026-11-21): G2048_PIPE 2, 4, 6 and 8 for the live player (copy of runs/player.conf of 21:40:
# luck_v22f, blkz, UMFORCED), 100 games of leaf_f94_16384 seed 7 (reference b61e292c5191) and 500 games from an empty board, seed 30001
# (reference p4s_30001.out). Same bytes by construction; the cmp checks it.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live2.conf
left() { echo $(( END - $(date +%s) )); }
for spec in p2_16:2:16 p4_16:4:16 p6_16:6:16 p8_16:8:16 p2_0:2:0 p4_0:4:0 p6_0:6:0 p8_0:8:0; do IFS=: read T K L <<< "$spec"
  if [ $L = 16 ]; then G=100; S=7; POOL=$M/pools/leaf_f94_16384.bin; REF=$N/umf_ref.out; NEED=100; else G=500; S=30001; POOL=$P/pool_start.bin; REF=$P/p4s_30001.out; NEED=700; fi
  [ $(left) -lt $NEED ] && { echo "$T skipped: $(left) s left"; continue; }
  G2048_PIPE=$K timeout $(( $(left) - 5 )) /usr/bin/time -f "$T (PIPE $K, $G games): %e s wall, %U s user, %M kB max resident" bash runs/player.sh $G $S $N/pp_$T.out $POOL 2>&1 | grep -E "wall|panicked|failed"
  grep -h "server busy" $N/pp_$T.log | sed 's/.*requests to the GPU/requests/' | cut -c1-140
  cmp -s $REF $N/pp_$T.out && echo "$T: same bytes as the reference" || echo "$T: DIFFERENT from the reference"; done

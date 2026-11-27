#!/bin/bash
# memory pair of luck_v22n: NETDROP=0 against 1, 32 games of pool_start seed 30001, same conf otherwise
cd /home/amipo/workspace/Glass-of-water/g2048; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for d in 0 1; do G2048_NETDROP=$d bash runs/player.sh 32 30001 $S/ndm$d.out $S/pool_start.bin > $S/ndm$d.player 2>&1
  echo "NETDROP=$d: $(grep -E '^luck \| memory' $S/ndm$d.log) | $(grep -o 'G2048_NETDROP: [0-9]* MB' $S/ndm$d.log)"; done
head -32 $S/nd_30001.out | cmp - $S/ndm1.out && echo "first 32 games same bytes as the 500-game run"

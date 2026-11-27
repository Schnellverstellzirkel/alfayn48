#!/bin/bash
# r4dump.sh UNTIL_EPOCH: (1) a rung-4 node dump (every 40th request, 24 requests) from 100 whole-player games on the card (luck_v23);
# (2) the chain step by step on that dump (valorder_bench insert mode, G2048_STEPS=1), the combine output checked node by node
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
cd /home/amipo/workspace/Glass-of-water/g2048
rm -f $N/nodes_r4.dump
G2048_NODEDUMP=$N/nodes_r4.dump PLAYER_BIN=$N/luck_v23 timeout 200 /usr/bin/time -f "dump run: %e s wall" bash runs/player.sh 100 7 $N/r4dump.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked"
cmp $N/r4dump.out $N/r4_p1a.out && echo "dump run: same bytes as the player" || echo "dump run: DIFFERENT"
ls -la $N/nodes_r4.dump | awk '{print "dump", $5, "bytes"}'
( export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_STEPS=1
  timeout $(( END - $(date +%s) - 10 )) $N/valorder_bench_mlp $M/nets/j11_ema_f94.bin 8x6 $N/nodes_r4.dump 3 insert 2>&1 | grep -E "requests|step|chain|rest of|insert|rror" | grep -v registers )

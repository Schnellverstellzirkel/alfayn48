#!/bin/bash
# srv3.sh: why G2048_SERVERS=3 failed (luck_srv2 prints a server's error): 50 games of pool_start, seed 30001, live player
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live3.conf PLAYER_BIN=$N/luck_srv2
( while sleep 2; do nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits; done ) > $N/srv3.smi & SP=$!
G2048_SERVERS=3 bash runs/player.sh 50 30001 $N/srv3.out $P/pool_start.bin; kill $SP
grep -h "GPU server\|CUDA" $N/srv3.log | head -5; echo "card memory peak $(sort -n $N/srv3.smi | tail -1) MiB"
head -50 $P/p4s_30001.out | cmp -s - $N/srv3.out && echo "srv3: same bytes as the first 50 of p4s_30001" || echo "srv3: differs from the first 50 games of p4s_30001 (may be the pool order)"

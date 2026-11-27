#!/bin/bash
# srvmem.sh (architecture agent, 2026-11-22 03:40): card memory of G2048_SERVERS=2 and 3 on 500 games from empty (luck_srv2 prints a
# server's error; srv3.sh on 50 games passed with the same bytes, the 500-game run of 02:58 died at start: card memory suspected)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live3.conf PLAYER_BIN=$N/luck_srv2
for k in 2 3; do T=sm$k
  ( while sleep 1; do nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader,nounits; done ) > $N/$T.smi & SP=$!
  G2048_SERVERS=$k /usr/bin/time -f "$T: %e s wall" bash runs/player.sh 500 30001 $N/$T.out $P/pool_start.bin 2>&1 | grep -E "wall|failed"; kill $SP
  grep -h "GPU server\|CUDA" $N/$T.log | head -3 | cut -c1-200
  echo "$T: card memory peak $(cut -d, -f1 $N/$T.smi | sort -n | tail -1) MiB, card $(awk -F', ' '{u+=$2;n++} END {printf "%.0f", u/n}' $N/$T.smi)% busy"
  cmp -s $P/p4s_30001.out $N/$T.out && echo "$T: same bytes as p4s_30001" || echo "$T: DIFFERENT from p4s_30001"; done

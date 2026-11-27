#!/bin/bash
# graphchk2.sh (architecture agent, 2026-11-24, coordinator: is the card the ceiling): luck_graph2 = live luck.rs (2132af09ebec) + the
# 11-23 CUDA graph diffs (G2048_GRAPH=1: the chain from the hash zero to the combine as one graph on its own stream). Live conf
# (TSHRINK), 1,000 games of split28672 seed 51 per run: off, on, off, on. Bytes against tv.out (luck_v23 + TSHRINK). Per run: wall,
# user+sys CPU, server busy, requests.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; export PLAYER_BIN=$N/luck_graph2; P=$M/pools/own/split28672.bin
run() { local tag=$1; shift; local t0=$(date +%s.%N)
  ( env "$@" /usr/bin/time -f "%U %S" -o $N/gk_$tag.tm bash runs/player.sh 1000 51 $N/gk_$tag.out $P > /dev/null 2>&1 )
  local s=DIFFERENT; cmp -s $N/gk_$tag.out $N/tv.out && s=same
  echo "$tag: $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s wall, cpu $(awk '{printf "%.0f", $1 + $2}' $N/gk_$tag.tm) s, $s bytes as tv | $(grep -ho 'requests to the GPU.*the server busy [0-9.]* s' $N/gk_$tag.log | head -1 | sed 's/, [0-9]* chance nodes per request//')"; }
for k in 1 2; do run off$k X=0; run on$k G2048_GRAPH=1; done
echo "slot exit $(date +%H:%M)"

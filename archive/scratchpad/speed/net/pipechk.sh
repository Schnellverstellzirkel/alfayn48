#!/bin/bash
# pipechk.sh (architecture agent, 2026-11-24, coordinator: clients at 68 to 76% of their threads wait on round trips): the pipeline depth at
# FLIGHT 1024. Live conf and binary, 1,000 games of own/split28672 seed 51, 2 cores. live = PIPEAUTO 28672:0.5 (4 groups, paired early);
# p4, p6, p8 = G2048_PIPE 4, 6, 8 without PIPEAUTO (N/pc_nopa.conf). Two rounds, interleaved, since other clients share the server.
# Bytes: every run against live round 1. Per run: wall, user+sys CPU, server busy, requests.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN PLAYER_DROP; P=$M/pools/own/split28672.bin; G=1000
run() { local tag=$1 conf=$2 pipe=$3; local t0=$(date +%s.%N)
  ( export PLAYER_CONF=$conf; [ -n "$pipe" ] && export G2048_PIPE=$pipe; /usr/bin/time -f "%U %S" -o $N/pp_$tag.tm bash runs/player.sh $G 51 $N/pp_$tag.out $P > /dev/null 2>&1 )
  local s=DIFFERENT; cmp -s $N/pp_$tag.out $N/pp_live1.out && s=same
  echo "$tag: $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s wall, cpu $(awk '{printf "%.0f", $1 + $2}' $N/pp_$tag.tm) s, $(wc -l < $N/pp_$tag.out) lines, $s bytes | $(grep -ho 'requests to the GPU.*the server busy [0-9.]* s' $N/pp_$tag.log | head -1 | sed 's/, [0-9]* chance nodes per request//')"; }
for k in 1 2; do run live$k runs/player.conf ""; run p4_$k $N/pc_nopa.conf 4; run p6_$k $N/pc_nopa.conf 6; run p8_$k $N/pc_nopa.conf 8; done
echo "slot exit $(date +%H:%M)"

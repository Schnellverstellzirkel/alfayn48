#!/bin/bash
# autopipe.sh UNTIL_EPOCH (architecture agent, 2026-11-21): adaptive groups G2048_PIPEAUTO=28672:0.5 (four groups while half the asking
# games of a worker are at a tile sum of 28672 or more, else two) against PIPE 2, same binary luck_auto2, live player (copy of
# runs/player.conf of 21:40), 500 games from an empty board, seed 30001, against p4s_30001.out; order base, auto, auto, base
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; END=$1
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live2.conf PLAYER_BIN=$N/luck_auto2
left() { echo $(( END - $(date +%s) )); }
for spec in "ap_b1:" "ap_a1:G2048_PIPEAUTO=28672:0.5" "ap_a2:G2048_PIPEAUTO=28672:0.5" "ap_b2:"; do T=${spec%%:*}; E=${spec#*:}
  [ $(left) -lt 700 ] && { echo "$T skipped: $(left) s left"; continue; }
  env $E timeout $(( $(left) - 5 )) /usr/bin/time -f "$T ($E): %e s wall, %U s user" bash runs/player.sh 500 30001 $N/$T.out $P/pool_start.bin 2>&1 | grep -E "wall|panicked|failed"
  grep -h "server busy" $N/$T.log | sed 's/.*requests to the GPU/requests/' | cut -c1-330
  cmp -s $P/p4s_30001.out $N/$T.out && echo "$T: same bytes as p4s_30001" || echo "$T: DIFFERENT from p4s_30001"; done

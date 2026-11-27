#!/bin/bash
# r4flight.sh UNTIL_EPOCH: whole player at rung 4 on the card (pinned BIN of runs/player.conf), 1,024 games of the 16384 pool, seed 7:
# FLIGHT 256 (player.conf) against 512 (a copy of the conf with FLIGHT=512). Same bytes required; games per second over the whole run.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
cd /home/amipo/workspace/Glass-of-water/g2048
left() { echo $(( END - $(date +%s) )); }
# first (about 1 min): the value kernel with early loads against the live form, on the saved node dump (rung 3), values compared slot by slot
( export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_VMLP=1
  timeout 240 $N/valorder_bench_mlp $M/nets/j11_ema_f94.bin 8x6 $N/nodes.dump 3 insert 2>&1 | grep -E "registers|value kernel|requests|rror" | grep -E "vb_mlp|vb_lb|ch_value_p|value kernel|requests|rror" )
for spec in f256:runs/player.conf f512:$N/player_f512.conf; do IFS=: read T C <<< "$spec"; l=$(left); [ $l -lt 300 ] && { echo "$T skipped: $l s left"; continue; }
  PLAYER_CONF=$C timeout $(( l - 5 )) /usr/bin/time -f "$T: %e s wall, %U s user, %M KB" bash runs/player.sh 1024 7 $N/r4fl_$T.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked"
  grep -h "busy" $N/r4fl_$T.log | sed 's/.*requests to the GPU/requests/' | cut -c1-140; nvidia-smi --query-gpu=memory.used --format=csv,noheader; done
md5sum $N/r4fl_*.out | cut -c1-12 | sort | uniq -c

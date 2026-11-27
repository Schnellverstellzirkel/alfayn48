#!/bin/bash
# zc1.sh (architecture agent, 2026-11-24): the decoded block cache of the masked tables (luck_z G2048_ZCACHE=N) on the one-walk client
# (G2048_TAPE=1 G2048_TPF=7). Live conf, 500 games of split28672 seed 51, each run pinned at its start to the two threads of one core.
# perf stat with software events. Bytes against pf1_A.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
run() { local tag=$1 zc=$2
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$N/luck_z PSOUT=$N/zc1_$tag.ps G2048_TAPE=1 G2048_TPF=7 G2048_ZCACHE=$zc PLAYER_BIN=$N/swwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/zc1_$tag.out $P > /dev/null 2>&1
  local s=DIFFERENT; cmp -s $N/zc1_$tag.out $N/pf1_A.out && s=same
  echo "$tag on $pair: $(grep -v '^#' $N/zc1_$tag.ps | grep . | awk -F, '{printf "%s %s, ", $3, $1}') $(grep -o '[0-9.]* s since the GPU was ready' $N/zc1_$tag.log) | $(grep -o 'block reads.*' $N/zc1_$tag.log) | bytes $s"; }
echo "start $(date +%H:%M:%S)"
run z0 0
run z256 256
run z4k 4096
run z0b 0
echo "slot exit $(date +%H:%M)"

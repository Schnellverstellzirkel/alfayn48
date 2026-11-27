#!/bin/bash
# prof2.sh (architecture agent, 2026-11-24): flat profile of the one-walk client (luck_tape2 G2048_TAPE=1 G2048_TPF=7), pinned to 2 cpus at start.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
env BINX=$N/luck_tape2 PROUT=$N/prof2.data G2048_TAPE=1 G2048_TPF=7 PLAYER_BIN=$N/precwrap2.sh taskset -c $pair bash runs/player.sh 500 51 $N/prof2.out $P > /dev/null 2>&1
cmp -s $N/pf1_A.out $N/prof2.out && echo "same bytes as pf1_A" || echo "DIFFERENT from pf1_A"
echo "slot exit $(date +%H:%M)"

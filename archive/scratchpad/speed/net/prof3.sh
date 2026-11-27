#!/bin/bash
# prof3.sh (architecture agent, 2026-11-24): where the DRAM fills of the live one-walk client are (luck_v24, live conf), sampled every 10,007 fills.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
env BINX=$M/bin/luck_v24 PROUT=$N/prof3.data PLAYER_BIN=$N/precwrap3.sh taskset -c $pair bash runs/player.sh 500 51 $N/prof3g.out $P > /dev/null 2>&1
cmp -s $N/prof3g.out $N/pf1_A.out && echo "same bytes as pf1_A" || echo "DIFFERENT from pf1_A"
echo "slot exit $(date +%H:%M)"

#!/bin/bash
# st2.sh (architecture agent, 2026-11-24): stacks of the clock_gettime calls of the live client, 24 games.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
echo "start $(date +%H:%M:%S) on $pair"
env BINX=$M/bin/luck_v24 STOUT=$N/st2.txt PLAYER_BIN=$N/stkwrap.sh taskset -c $pair bash runs/player.sh 24 51 $N/st2.out $P > /dev/null 2>&1
grep -c clock_gettime $N/st2.txt
echo "slot exit $(date +%H:%M)"

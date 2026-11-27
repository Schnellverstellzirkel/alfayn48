#!/bin/bash
# st1.sh (architecture agent, 2026-11-24): syscall counts of the live client (luck_v24 TAPE=1 TPF=7) under strace -f -c, 200 games of split28672 seed 51.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
echo "start $(date +%H:%M:%S) on $pair"
env BINX=$M/bin/luck_v24 STOUT=$N/st1.txt PLAYER_BIN=$N/stwrap.sh taskset -c $pair bash runs/player.sh 200 51 $N/st1.out $P > /dev/null 2>&1
head -25 $N/st1.txt; grep -o '[0-9]* requests to the GPU, [0-9]* chance nodes per request, [0-9.]* s since' $N/st1.log
echo "slot exit $(date +%H:%M)"

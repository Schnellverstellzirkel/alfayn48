#!/bin/bash
# cnt1.sh (architecture agent, 2026-11-24): census of the walk (luck_cnt), live conf (TAPE=1 TPF=7), 500 games of split28672 seed 51.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
PLAYER_BIN=$N/luck_cnt taskset -c $pair bash runs/player.sh 500 51 $N/cnt1g.out $P > /dev/null 2>&1
cmp -s $N/cnt1g.out $N/pf1_A.out && echo "same bytes as pf1_A" || echo "DIFFERENT from pf1_A"
grep -E "walk census|requests to the GPU" $N/cnt1g.log | cut -c1-400
echo "slot exit $(date +%H:%M)"

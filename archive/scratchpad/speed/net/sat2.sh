#!/bin/bash
# sat2.sh K (architecture agent, 2026-11-24): card saturation with two client processes, as production runs them (one job of
# one core each). Each job waits for the other at a barrier (at most 150 s, then it runs alone and says so), plays 500 games
# with luck_lev8 at LEV 984 (phase Q), waits again, then 500 games with luck_v24 (phase V). The two run at the same time.
K=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
bar() { touch $N/sat_bar_$1_$K; for i in $(seq 150); do [ -f $N/sat_bar_$1_1 ] && [ -f $N/sat_bar_$1_2 ] && return 0; sleep 1; done; echo "client $K: barrier $1 timed out, alone"; }
for ph in Q V; do
  if [ $ph = Q ]; then b=$N/luck_lev8; l=984; else b=$M/bin/luck_v24; l=0; fi
  bar $ph; echo "client $K $ph start $(date +%H:%M:%S.%N | cut -c1-12) on $pair"
  env G2048_LEV=$l PLAYER_BIN=$b taskset -c $pair bash runs/player.sh 500 51 $N/sat_$ph$K.out $P > /dev/null 2>&1
  echo "client $K $ph end $(date +%H:%M:%S.%N | cut -c1-12) $(grep -o '[0-9.]* s since the GPU was ready, the server busy [0-9.]* s' $N/sat_$ph$K.log)"
  cmp -s $N/pf1_A.out $N/sat_$ph$K.out && echo "client $K $ph same bytes as pf1_A" || echo "client $K $ph DIFFERENT"
done

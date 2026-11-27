#!/bin/bash
# rv1.sh (architecture agent, 2026-11-24): reverse-order prefetch of the children (luck_rv G2048_TPF bit 8) on the one-walk client, A B A B:
# A TAPE=1 TPF=7 (live) | B TAPE=1 TPF=15 (bit 8 in place of bit 1). Live conf, 500 games of split28672 seed 51, pinned per run, perf stat.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
for i in $(seq 120); do [ -x $N/luck_rv ] && break; sleep 10; done; [ -x $N/luck_rv ] || { echo "no luck_rv"; exit 3; }
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
run() { local tag=$1 tpf=$2
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$N/luck_rv PSOUT=$N/rv1_$tag.ps PLAYER_CONF=$N/conf_x.sh TAPEX=1 TPFX=$tpf PLAYER_BIN=$N/pstatwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/rv1_$tag.out $P > /dev/null 2>&1; echo "$tag on $pair done $(date +%H:%M:%S)"; }
echo "start $(date +%H:%M:%S)"
run A1 7; run B1 15; run A2 7; run B2 15
for t in A1 B1 A2 B2; do cmp -s $N/pf1_A.out $N/rv1_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N rv1 A1 B1 A2 B2
echo "slot exit $(date +%H:%M)"

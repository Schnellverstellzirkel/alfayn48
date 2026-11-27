#!/bin/bash
# lev2.sh (architecture agent, 2026-11-24): second round of the G2048_LEV levers with luck_lev2: the leaf filter per worker thread, sizes 10 and 12, and the stack 8+16. Pinned per run, live conf,
# 500 games of split28672 seed 51, perf stat, bytes against pf1_A. A = LEV 0, F = 4 (filter), B = 8+16, BF = B with the filter, B1 = B with the switch, V = luck_v24.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
for i in $(seq 120); do [ -x $N/luck_lev2 ] && break; sleep 10; done; [ -x $N/luck_lev2 ] || { echo "no luck_lev2"; exit 3; }
echo "start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 lev=$3 prof=$4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/lev2_$tag.ps G2048_LEV=$lev $prof PLAYER_BIN=$N/pstatwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/lev2_$tag.out $P > /dev/null 2>&1; echo "$tag on $pair done $(date +%H:%M:%S)"; }
run A $N/luck_lev2 0
run V /mnt/steamlibrary/g2048math/bin/luck_v24 0
run F10 $N/luck_lev2 4
run F12 $N/luck_lev2 4 G2048_LEVF=12
run B $N/luck_lev2 24
run BF $N/luck_lev2 28
run B1 $N/luck_lev2 25
run A2 $N/luck_lev2 0
run B2 $N/luck_lev2 24
run BF2 $N/luck_lev2 28 G2048_LEVF=12
run A3 $N/luck_lev2 0
run V2 /mnt/steamlibrary/g2048math/bin/luck_v24 0
for t in A V F10 F12 B BF B1 A2 B2 BF2 A3 V2; do cmp -s $N/pf1_A.out $N/lev2_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N lev2 A V F10 F12 B BF B1 A2 B2 BF2 A3 V2
for t in F10 F12 BF BF2; do echo "$t $(grep -o "leaf filter: [0-9]* checks, [0-9]* hits" $N/lev2_$t.log)"; done
echo "slot exit $(date +%H:%M)"


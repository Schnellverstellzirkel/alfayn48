#!/bin/bash
# lev1.sh (architecture agent, 2026-11-24): the G2048_LEV speed levers of luck_lev, each run pinned at its start to 2 cpus (first CPU of the
# job and its sibling). Live conf, 500 games of split28672 seed 51, perf stat; bytes against pf1_A. A = LEV 0; X = all of 1+2+4+8+16 (31);
# then each bit alone, 32 (.zk mapped too) with 2, and G = luck_v24 with G2048_GPUPROF=2 (card time per step).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
for i in $(seq 120); do [ -x $N/luck_lev ] && break; sleep 10; done; [ -x $N/luck_lev ] || { echo "no luck_lev"; exit 3; }
echo "start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 lev=$3 prof=$4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/lev1_$tag.ps G2048_LEV=$lev $prof PLAYER_BIN=$N/pstatwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/lev1_$tag.out $P > /dev/null 2>&1; echo "$tag on $pair done $(date +%H:%M:%S)"; }
run A $N/luck_lev 0
run X $N/luck_lev 31
run A2 $N/luck_lev 0
run X2 $N/luck_lev 31
run L1 $N/luck_lev 1
run L2 $N/luck_lev 2
run L4 $N/luck_lev 4
run L8 $N/luck_lev 8
run L16 $N/luck_lev 16
run L34 $N/luck_lev 34
run X3 $N/luck_lev 63
run A3 $N/luck_lev 0
run G $M/bin/luck_v24 0 G2048_GPUPROF=2
for t in A X A2 X2 L1 L2 L4 L8 L16 L34 X3 A3 G; do cmp -s $N/pf1_A.out $N/lev1_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N lev1 A X A2 X2 L1 L2 L4 L8 L16 L34 X3 A3 G
grep -h "steps in s" $N/lev1_G.log | grep -o "steps in s.*" | cut -c1-400
echo "slot exit $(date +%H:%M)"

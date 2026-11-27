#!/bin/bash
# d2sp.sh (architecture agent, 2026-11-24): speed of the depth-2 card path, luck_lev4, pinned per run, live conf, 500 games of split28672
# seed 51, perf stat, bytes against pf1_A. V = luck_v24, Q = LEV 216 (depth 2 on the card + 16 + 8), B = 24, D = 192; GQ and GV with G2048_GPUPROF=2.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
for i in $(seq 120); do [ -x $N/luck_lev4 ] && break; sleep 10; done; [ -x $N/luck_lev4 ] || { echo "no luck_lev4"; exit 3; }
echo "start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 lev=$3 prof=$4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/d2sp_$tag.ps G2048_LEV=$lev $prof PLAYER_BIN=$N/pstatwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/d2sp_$tag.out $P > /dev/null 2>&1; echo "$tag on $pair done $(date +%H:%M:%S)"; }
run V /mnt/steamlibrary/g2048math/bin/luck_v24 0
run Q $N/luck_lev4 216
run B $N/luck_lev4 24
run D $N/luck_lev4 192
run V2 /mnt/steamlibrary/g2048math/bin/luck_v24 0
run Q2 $N/luck_lev4 216
run GQ $N/luck_lev4 216 G2048_GPUPROF=2
run GV /mnt/steamlibrary/g2048math/bin/luck_v24 0 G2048_GPUPROF=2
for t in V Q B D V2 Q2 GQ GV; do cmp -s $N/pf1_A.out $N/d2sp_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N d2sp V Q B D V2 Q2 GQ GV
for t in GQ GV; do echo "$t $(grep -o "steps in s.*" $N/d2sp_$t.log | cut -c1-200)"; done
echo "slot exit $(date +%H:%M)"

#!/bin/bash
# d2sp8.sh (architecture agent, 2026-11-24): the 64-game byte check of luck_lev8 (LEV 960 and 984, with and without the freeze), then
# 500-game speed runs, pinned, perf stat, bytes against pf1_A. V = luck_v24, Q = 984 (depth 2 on the card, resident, unique children, 16, 8), R = 472 (resident, children not made unique), the check repeated with G2048_GPUCHUNK=4096 so every request spans parts, B = 24, GQ with G2048_GPUPROF=2.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
for i in $(seq 120); do [ -x $N/luck_lev8 ] && break; sleep 10; done; [ -x $N/luck_lev8 ] || { echo "no luck_lev8"; exit 3; }
bash $N/d2chk.sh $N/luck_lev8 d2c8 960 984 | grep -v "slot exit"; for t in D S; do cmp -s $N/d2r_R.out $N/d2c8_$t.out || { echo "d2c8 $t differs: no speed runs"; exit 4; }; done; for t in DF SF; do cmp -s $N/d2r_RF.out $N/d2c8_$t.out || { echo "d2c8 $t differs: no speed runs"; exit 4; }; done
G2048_GPUCHUNK=4096 bash $N/d2chk.sh $N/luck_lev8 d2c8s 960 984 | grep -v "slot exit"; for t in D S; do cmp -s $N/d2r_R.out $N/d2c8s_$t.out || { echo "d2c8s $t differs: no speed runs"; exit 4; }; done; for t in DF SF; do cmp -s $N/d2r_RF.out $N/d2c8s_$t.out || { echo "d2c8s $t differs: no speed runs"; exit 4; }; done
echo "start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 lev=$3 prof=$4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/d2sp8_$tag.ps G2048_LEV=$lev $prof PLAYER_BIN=$N/pstatwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/d2sp8_$tag.out $P > /dev/null 2>&1; echo "$tag on $pair done $(date +%H:%M:%S)"; }
run V /mnt/steamlibrary/g2048math/bin/luck_v24 0
run Q $N/luck_lev8 984
run R $N/luck_lev8 472
run V2 /mnt/steamlibrary/g2048math/bin/luck_v24 0
run Q2 $N/luck_lev8 984
run B $N/luck_lev8 24
run GQ $N/luck_lev8 984 G2048_GPUPROF=2
for t in V Q R V2 Q2 B GQ; do cmp -s $N/pf1_A.out $N/d2sp8_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N d2sp8 V Q R V2 Q2 B GQ
for t in GQ; do echo "$t $(grep -o "steps in s.*" $N/d2sp8_$t.log | cut -c1-200)"; done
echo "slot exit $(date +%H:%M)"

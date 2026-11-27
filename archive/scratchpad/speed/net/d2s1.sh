#!/bin/bash
# d2s1.sh (architecture agent, 2026-11-24): luck_lev10 = luck_v25 + G2048_D2AUTO + bit 1024 (one sync in the depth-2 block instead of
# three). Byte checks on 64 games at LEV 2008 (984 + 1024) at two part sizes, then 500-game runs: Q 984, S1 2008, V luck_v24, GS = 2008 with GPUPROF=2.
# PLAYER_CONF is a copy of the live conf whose G2048_LEV line takes the environment.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
for i in $(seq 120); do [ -x $N/luck_lev10 ] && break; sleep 10; done; [ -x $N/luck_lev10 ] || { echo "no luck_lev10"; exit 3; }
export PLAYER_CONF=$N/player.conf.lev
bash $N/d2chk.sh $N/luck_lev10 d2c10 2008 2008 | grep -v "slot exit"; grep -ho "depth-2 calls.*" $N/d2c10_D.log $N/d2c10_DF.log | cut -c1-80
G2048_GPUCHUNK=4096 bash $N/d2chk.sh $N/luck_lev10 d2c10s 2008 2008 | grep -v "slot exit"; grep -ho "depth-2 calls.*" $N/d2c10s_D.log $N/d2c10s_DF.log | cut -c1-80
for t in d2c10 d2c10s; do for u in D S; do cmp -s $N/d2r_R.out $N/${t}_$u.out || { echo "$t $u differs: no speed runs"; exit 4; }; done; for u in DF SF; do cmp -s $N/d2r_RF.out $N/${t}_$u.out || { echo "$t $u differs: no speed runs"; exit 4; }; done; done
echo "start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 lev=$3 prof=$4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/d2s1_$tag.ps G2048_LEV=$lev $prof PLAYER_BIN=$N/pstatwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/d2s1_$tag.out $P > /dev/null 2>&1; echo "$tag on $pair done $(date +%H:%M:%S)"; }
run Q $N/luck_lev10 984
run S1 $N/luck_lev10 2008
run V /mnt/steamlibrary/g2048math/bin/luck_v24 0
run Q2 $N/luck_lev10 984
run S1b $N/luck_lev10 2008
run GS $N/luck_lev10 2008 G2048_GPUPROF=2
for t in Q S1 V Q2 S1b GS; do cmp -s $N/pf1_A.out $N/d2s1_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N d2s1 Q S1 V Q2 S1b GS
echo "GS $(grep -o "steps in s.*" $N/d2s1_GS.log | cut -c1-200)"
echo "slot exit $(date +%H:%M)"

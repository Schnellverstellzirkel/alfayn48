#!/bin/bash
# d2au.sh (architecture agent, 2026-11-24): luck_lev9 = luck_v25 + G2048_D2AUTO (the share of depth-2 calls steered by the server busy
# fraction). Byte checks on 64 games with a mixed share (target 30 and 60, gain 2, one at G2048_GPUCHUNK=4096), then 500-game runs:
# V luck_v24, Q 984, A92 and A85 = 984 with G2048_D2AUTO=92 and 85.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
for i in $(seq 120); do [ -x $N/luck_lev9 ] && break; sleep 10; done; [ -x $N/luck_lev9 ] || { echo "no luck_lev9"; exit 3; }
env -u G2048_LEV bash runs/player.sh 64 51 $N/live25.out $P > /dev/null 2>&1; cmp -s $N/d2r_R.out $N/live25.out && echo "live conf (v25, no env) 64 games: same bytes as R" || { echo "live conf DIFFERENT from R"; exit 5; }
G2048_D2AUTO=30 G2048_D2GAIN=2 bash $N/d2chk.sh $N/luck_lev9 d2c9a 984 984 | grep -v "slot exit"; grep -ho "depth-2 calls.*" $N/d2c9a_D.log $N/d2c9a_DF.log | cut -c1-80
G2048_D2AUTO=60 G2048_D2GAIN=2 G2048_GPUCHUNK=4096 bash $N/d2chk.sh $N/luck_lev9 d2c9b 984 984 | grep -v "slot exit"; grep -ho "depth-2 calls.*" $N/d2c9b_D.log $N/d2c9b_DF.log | cut -c1-80
for t in d2c9a d2c9b; do for u in D S; do cmp -s $N/d2r_R.out $N/${t}_$u.out || { echo "$t $u differs: no speed runs"; exit 4; }; done; for u in DF SF; do cmp -s $N/d2r_RF.out $N/${t}_$u.out || { echo "$t $u differs: no speed runs"; exit 4; }; done; done
echo "start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 lev=$3 prof=$4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/d2au_$tag.ps G2048_LEV=$lev $prof PLAYER_BIN=$N/pstatwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/d2au_$tag.out $P > /dev/null 2>&1; echo "$tag on $pair done $(date +%H:%M:%S)"; }
run V /mnt/steamlibrary/g2048math/bin/luck_v24 0
run Q $N/luck_lev9 984
run A92 $N/luck_lev9 984 G2048_D2AUTO=92
run A85 $N/luck_lev9 984 G2048_D2AUTO=85
run Q2 $N/luck_lev9 984
run A92b $N/luck_lev9 984 G2048_D2AUTO=92
run A85b $N/luck_lev9 984 G2048_D2AUTO=85
for t in V Q A92 A85 Q2 A92b A85b; do cmp -s $N/pf1_A.out $N/d2au_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N d2au V Q A92 A85 Q2 A92b A85b
for t in A92 A85 A92b A85b; do echo "$t $(grep -o "depth-2 calls.*" $N/d2au_$t.log | cut -c1-80)"; done
echo "slot exit $(date +%H:%M)"

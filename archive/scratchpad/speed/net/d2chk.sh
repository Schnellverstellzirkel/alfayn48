#!/bin/bash
# d2chk.sh BIN TAG (architecture agent, 2026-11-24): byte check of the depth-2 requests (G2048_LEV bit 64) on 64 games of split28672
# seed 51: live conf, and live conf with the freeze of technique T1 (--tfreeze 7:4:0:4:99999999:128) so the freeze word is used at
# both levels. R = luck_v24, D = BIN with LEV 64, S = BIN with LEV 88 (64 + the passing levers 16 and 8).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
BIN=$1; T=$2; LD=${3:-64}; LS=${4:-88}
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
echo "start $(date +%H:%M:%S) on $pair"
run() { local out=$1 bin=$2 lev=$3; shift 3; local t0=$(date +%s)
  env G2048_LEV=$lev PLAYER_BIN=$bin taskset -c $pair bash runs/player.sh 64 51 $N/$out.out $P "$@" > /dev/null 2>&1; echo "$out $(( $(date +%s) - t0 )) s"; }
[ -f $N/d2r_R.out ] || run d2r_R $M/bin/luck_v24 0
[ -f $N/d2r_RF.out ] || run d2r_RF $M/bin/luck_v24 0 --tfreeze 7:4:0:4:99999999:128
run ${T}_D $BIN $LD
run ${T}_DF $BIN $LD --tfreeze 7:4:0:4:99999999:128
run ${T}_S $BIN $LS
run ${T}_SF $BIN $LS --tfreeze 7:4:0:4:99999999:128
for t in D S; do cmp -s $N/d2r_R.out $N/${T}_$t.out && echo "$t same bytes as R" || echo "$t DIFFERENT from R"; done
for t in DF SF; do cmp -s $N/d2r_RF.out $N/${T}_$t.out && echo "$t same bytes as RF" || echo "$t DIFFERENT from RF"; done
grep -h "tfreeze\|freeze" $N/${T}_DF.log | head -2 | cut -c1-200; tail -1 $N/${T}_D.log | cut -c1-200
echo "slot exit $(date +%H:%M)"

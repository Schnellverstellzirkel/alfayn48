#!/bin/bash
# adchk25.sh (architecture agent, 2026-11-24): adoption checks of luck_v25 (repo source with the depth-2 card path behind G2048_LEV).
# 1: v25 LEV 984, 1,000 games of split28672 seed 51, against pp_live1 | 2: v25 LEV 984, seed 52, against v23 (ad_v23s52) |
# 3: v25 with LEV unset (the default path), seed 52. Each run pinned at its start to the two threads of one core. The conf's TAPE=1 TPF=7 apply.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN G2048_LEV; P=$M/pools/own/split28672.bin
run() { local tag=$1 bin=$2 games=$3 seed=$4; shift 4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/ad25_$tag.ps PLAYER_BIN=$N/pstatwrap.sh "$@" taskset -c $pair bash runs/player.sh $games $seed $N/ad25_$tag.out $P > /dev/null 2>&1
  echo "$tag on $pair: CPU $(grep task-clock $N/ad25_$tag.ps | cut -d, -f1) ms, $(grep -o '[0-9.]* s since the GPU was ready' $N/ad25_$tag.log), $(tail -1 $N/ad25_$tag.log | grep -o '32768 [0-9.]*%')"; }
[ -x $N/luck_v25 ] || { echo "no luck_v25"; exit 3; }
echo "start $(date +%H:%M:%S)"
run on51 $N/luck_v25 1000 51 G2048_LEV=984
run on52 $N/luck_v25 500 52 G2048_LEV=984
run off52 $N/luck_v25 500 52
cmp -s $N/ad25_on51.out $N/pp_live1.out && echo "on51 same bytes as pp_live1" || echo "on51 DIFFERENT from pp_live1"
cmp -s $N/ad25_on52.out $N/ad_v23s52.out && echo "on52 same bytes as v23s52" || echo "on52 DIFFERENT from v23s52"
cmp -s $N/ad25_off52.out $N/ad_v23s52.out && echo "off52 same bytes as v23s52" || echo "off52 DIFFERENT from v23s52"
echo "slot exit $(date +%H:%M)"

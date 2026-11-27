#!/bin/bash
# adchk.sh (architecture agent, 2026-11-24): adoption checks of the one walk (luck_v24 = repo source with G2048_TAPE / G2048_TPF).
# 1: v24 TAPE=1 TPF=7, 1,000 games of split28672 seed 51, against pp_live1 | 2: v23, 500 games seed 52 | 3: v24 TAPE=1 TPF=7, seed 52 |
# 4: v24 with neither variable, seed 52 (off). Each run pinned at its start to the two threads of one core.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN G2048_TAPE G2048_TPF; P=$M/pools/own/split28672.bin
run() { local tag=$1 bin=$2 games=$3 seed=$4; shift 4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/ad_$tag.ps PLAYER_BIN=$N/pstatwrap.sh "$@" taskset -c $pair bash runs/player.sh $games $seed $N/ad_$tag.out $P > /dev/null 2>&1
  echo "$tag on $pair: CPU $(grep task-clock $N/ad_$tag.ps | cut -d, -f1) ms, $(grep -o '[0-9.]* s since the GPU was ready' $N/ad_$tag.log), $(tail -1 $N/ad_$tag.log | grep -o '32768 [0-9.]*%')"; }
for i in $(seq 120); do [ -x $N/luck_v24 ] && break; sleep 10; done; [ -x $N/luck_v24 ] || { echo "no luck_v24"; exit 3; }
echo "start $(date +%H:%M:%S)"
run on51 $N/luck_v24 1000 51 G2048_TAPE=1 G2048_TPF=7
run v23s52 $M/bin/luck_v23 500 52
run on52 $N/luck_v24 500 52 G2048_TAPE=1 G2048_TPF=7
run off52 $N/luck_v24 500 52
cmp -s $N/ad_on51.out $N/pp_live1.out && echo "on51 same bytes as pp_live1" || echo "on51 DIFFERENT from pp_live1"
cmp -s $N/ad_on52.out $N/ad_v23s52.out && echo "on52 same bytes as v23s52" || echo "on52 DIFFERENT from v23s52"
cmp -s $N/ad_off52.out $N/ad_v23s52.out && echo "off52 same bytes as v23s52" || echo "off52 DIFFERENT from v23s52"
echo "slot exit $(date +%H:%M)"

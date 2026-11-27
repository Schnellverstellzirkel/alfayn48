#!/bin/bash
# sat.sh (architecture agent, 2026-11-24): card saturation. Two clients at once, each on its own core pair, 500 games each:
# phase Q = luck_lev8 at LEV 984, phase V = luck_v24. Aggregate games per hour against one client (d2sp8: Q 25-26k, V 19-22k).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
cpus=$(taskset -pc $$ | awk -F': ' '{print $2}'); echo "cpus $cpus"
c1=$(echo $cpus | tr ',-' '  ' | awk '{print $1}'); p1=$(cat /sys/devices/system/cpu/cpu$c1/topology/thread_siblings_list)
c2=""; for c in $(python3 -c "import sys; s='$cpus'; out=[]
for part in s.split(','):
    a,_,b=part.partition('-'); out += list(range(int(a), int(b or a)+1))
print(' '.join(map(str,out)))"); do q=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list); [ "$q" != "$p1" ] && { p2=$q; break; }; done
echo "pairs $p1 and $p2"
one() { local tag=$1 bin=$2 lev=$3 pair=$4; env G2048_LEV=$lev PLAYER_BIN=$bin taskset -c $pair bash runs/player.sh 500 51 $N/sat_$tag.out $P > /dev/null 2>&1; }
for ph in Q V; do
  if [ $ph = Q ]; then b=$N/luck_lev8; l=984; else b=$M/bin/luck_v24; l=0; fi
  t0=$(date +%s.%N); one ${ph}1 $b $l $p1 & one ${ph}2 $b $l $p2 & wait; t1=$(date +%s.%N)
  w=$(python3 -c "print(round($t1-$t0,1))"); echo "$ph two clients: wall $w s, $(python3 -c "print(round(1000*3600/($t1-$t0)))") games/h together"
  for k in 1 2; do grep -o "the server busy [0-9.]* s of them\|[0-9.]* s since the GPU was ready" $N/sat_$ph$k.log | tr '\n' ' '; cmp -s $N/pf1_A.out $N/sat_$ph$k.out && echo "$ph$k same bytes as pf1_A" || echo "$ph$k DIFFERENT"; done
done
echo "slot exit $(date +%H:%M)"

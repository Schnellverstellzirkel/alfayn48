#!/bin/bash
# tp2.sh (architecture agent, 2026-11-24): the one-walk modes, each run pinned at its start to 2 cpus of the job (the first CPU of the job's
# current affinity and its sibling), so every run has 2 workers. Live conf, 500 games of split28672 seed 51, perf stat; bytes against pf1_A.
# K luck_v23 | P luck_tape2 TAPE=0 TPF=7 | T TAPE=1 TPF=7 | W TAPE=2 TPF=1 | W0 TAPE=2 TPF=0 | K2 luck_v23 | W2 = W again.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
for i in $(seq 120); do [ -x $N/luck_tape2 ] && break; sleep 10; done; [ -x $N/luck_tape2 ] || { echo "no luck_tape2"; exit 3; }
echo "start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 tape=$3 tpf=$4
  local c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); local pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
  env BINX=$bin PSOUT=$N/tp2_$tag.ps G2048_TAPE=$tape G2048_TPF=$tpf PLAYER_BIN=$N/pstatwrap.sh taskset -c $pair bash runs/player.sh 500 51 $N/tp2_$tag.out $P > /dev/null 2>&1; echo "$tag on $pair done $(date +%H:%M:%S)"; }
run K $M/bin/luck_v23 0 0
run P $N/luck_tape2 0 7
run T $N/luck_tape2 1 7
run W $N/luck_tape2 2 1
run W0 $N/luck_tape2 2 0
run K2 $M/bin/luck_v23 0 0
run W2 $N/luck_tape2 2 1
for t in K P T W W0 K2 W2; do cmp -s $N/pf1_A.out $N/tp2_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N tp2 K P T W W0 K2 W2
echo "slot exit $(date +%H:%M)"

#!/bin/bash
# pf1.sh (architecture agent, 2026-11-24): T1/T2 prefetch (luck_pf, G2048_TPF) and the flight size, one card client pinned to the two
# threads of one core, live conf, 500 games of split28672 seed 51. perf stat per run: CPU, cycles, DRAM fills. Runs:
# A luck_v23 | B luck_pf TPF=0 | C luck_pf TPF=7 | D luck_v23 FLIGHT 128 | E luck_pf TPF=7 FLIGHT 128 | F = A again.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
CPUS=$(taskset -pc $$ | awk -F': ' '{print $2}'); T0=$(echo $CPUS | tr ',-' '  ' | awk '{print $1}')
PAIR=$(cat /sys/devices/system/cpu/cpu$T0/topology/thread_siblings_list)
echo "job cpus $CPUS, client on $PAIR, start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 tpf=$3 conf=$4
  env BINX=$bin PSOUT=$N/pf1_$tag.ps G2048_TPF=$tpf PLAYER_CONF=$conf PLAYER_BIN=$N/pstatwrap.sh taskset -c $PAIR bash runs/player.sh 500 51 $N/pf1_$tag.out $P > /dev/null 2>&1
  local L=$N/pf1_$tag.log; local pl=$(grep -o '[0-9.]* s since the GPU was ready' $L | head -1 | cut -d' ' -f1)
  local nodes=$(grep -o '[0-9]* requests to the GPU, [0-9]* chance nodes per request' $L | awk '{print $1 * $5}')
  python3 - "$N/pf1_$tag.ps" "$tag" "$pl" "$nodes" "$(grep -o 'the server busy [0-9.]* s' $L | head -1)" <<'PY'
import sys
d = {}
for l in open(sys.argv[1]):
    f = l.strip().split(',')
    if len(f) > 3 and f[0].replace('.', '').isdigit(): d[f[2].split(':')[0]] = float(f[0])
tag, pl, nodes, srv = sys.argv[2], float(sys.argv[3]), float(sys.argv[4]), sys.argv[5]
cpu = d.get('task-clock', 0) / 1e3
print(f"{tag}: play {pl:.1f} s, {500 * 3600 / pl:.0f} games/h, CPU {cpu:.1f} s ({cpu / 500:.3f} s per game), nodes {nodes / 1e6:.1f} M, "
      f"cycles/node {d.get('cycles', 0) / nodes:.0f}, DRAM fills/node {d.get('ls_any_fills_from_sys.dram_io_all', 0) / nodes:.2f}, "
      f"sys fills/node {d.get('ls_dmnd_fills_from_sys.all', 0) / nodes:.2f}, IPC {d.get('instructions', 0) / max(1, d.get('cycles', 1)):.2f} | {srv}")
PY
}
run A $M/bin/luck_v23 0 runs/player.conf
run B $N/luck_pf 0 runs/player.conf
run C $N/luck_pf 7 runs/player.conf
run D $M/bin/luck_v23 0 $N/conf_f128.sh
run E $N/luck_pf 7 $N/conf_f128.sh
run F $M/bin/luck_v23 0 runs/player.conf
for t in B C D E F; do cmp -s $N/pf1_A.out $N/pf1_$t.out && echo "$t same bytes as A" || echo "$t DIFFERENT from A"; done
echo "slot exit $(date +%H:%M)"

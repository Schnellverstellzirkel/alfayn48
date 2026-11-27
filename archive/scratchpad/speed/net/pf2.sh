#!/bin/bash
# pf2.sh (architecture agent, 2026-11-24): where the misses of a card client are. Live conf, 500 games of split28672 seed 51, on the job's cpus.
# G luck_pf TPF=0 perf stat with L2, L3, DRAM fills and TLB misses | H luck_pf TPF=7, the same | R luck_pf TPF=7 under perf record sampled
# on L2 TLB misses and DRAM fills.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
echo "job cpus $(taskset -pc $$ | awk -F': ' '{print $2}'), start $(date +%H:%M:%S)"
run() { local tag=$1 tpf=$2 wrap=$3
  env BINX=$N/luck_pf PSOUT=$N/pf2_$tag.ps PROUT=$N/pf2_$tag.data G2048_TPF=$tpf PLAYER_BIN=$wrap bash runs/player.sh 500 51 $N/pf2_$tag.out $P > /dev/null 2>&1
  echo "$tag done $(date +%H:%M:%S)"; }
run G 0 $N/pstatwrap2.sh
run H 7 $N/pstatwrap2.sh
run R 7 $N/precwrap.sh
for t in H R; do cmp -s $N/pf2_G.out $N/pf2_$t.out && echo "$t same bytes as G" || echo "$t DIFFERENT from G"; done
echo "slot exit $(date +%H:%M)"

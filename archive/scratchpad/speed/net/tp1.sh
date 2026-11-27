#!/bin/bash
# tp1.sh (architecture agent, 2026-11-24): one walk (luck_tape, G2048_TAPE=1) against two, live conf, 500 games of split28672 seed 51,
# perf stat. Bytes against pf1_A (luck_v23, the same games). K luck_v23 | L TAPE=0 TPF=7 | T TAPE=1 TPF=7 | U TAPE=1 TPF=0 | K2 = K again.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
echo "job cpus $(taskset -pc $$ | awk -F': ' '{print $2}'), start $(date +%H:%M:%S)"
run() { local tag=$1 bin=$2 tape=$3 tpf=$4
  env BINX=$bin PSOUT=$N/tp1_$tag.ps G2048_TAPE=$tape G2048_TPF=$tpf PLAYER_BIN=$N/pstatwrap.sh bash runs/player.sh 500 51 $N/tp1_$tag.out $P > /dev/null 2>&1; echo "$tag done $(date +%H:%M:%S)"; }
run K $M/bin/luck_v23 0 0
run L $N/luck_tape 0 7
run T $N/luck_tape 1 7
run U $N/luck_tape 1 0
run K2 $M/bin/luck_v23 0 0
for t in K L T U K2; do cmp -s $N/pf1_A.out $N/tp1_$t.out && echo "$t same bytes as pf1_A" || echo "$t DIFFERENT from pf1_A"; done
python3 $N/pfread.py $N tp1 K L T U K2
echo "slot exit $(date +%H:%M)"

#!/bin/bash
# data agent: one copy of f94 on the card for two flight players (CUDA IPC, G2048_GPUW, luck_gs = live src + the
# fastgpu switch). A server holds the weights. Arms, 500 games each of pool_start.bin: one2 = one player on 2 cores,
# one4 = one player on 4 cores, two = two players at once on 2 cores each (seeds 30001 and 30002). Bytes against
# p4s_30001 (ea6ac1f3de2d) and p4s_30002 (5edaf3f768d5). Card memory and use sampled every 5 s.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; G=$S/gs
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_BIN=$G/luck_gs G2048_GPUW=$G/h
C=($(python3 -c "import os; print(' '.join(map(str, sorted(os.sched_getaffinity(0)))))")); echo "cpus ${C[*]}"
H1=$(echo ${C[@]:0:$((${#C[@]}/2))} | tr ' ' ,); H2=$(echo ${C[@]:$((${#C[@]}/2))} | tr ' ' ,)
rm -f $G/h $G/stop; $G/repr_gpushare servenet /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin $G/h $G/stop & sv=$!
for i in $(seq 600); do [ -f $G/h ] && break; sleep 0.2; done; [ -f $G/h ] || { echo "no handle"; kill $sv; exit 1; }
nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader -l 5 > $G/smi.txt & sm=$!
play() { # name seed cpus threads
  local t0=$(date +%s.%N); RAYON_NUM_THREADS=$4 taskset -c $3 bash runs/player.sh 500 $2 $G/$1_$2.out $S/pool_start.bin > $G/$1_$2.txt 2>&1
  echo "$1 seed $2: $(echo "$(date +%s.%N) - $t0" | bc | cut -d. -f1) s on cpus $3, $4 threads; $(grep -h G2048_GPUW $G/$1_$2.log | head -1 | cut -c1-120)"; }
mark() { echo "--- $1 $(date +%s)" >> $G/smi.txt; }
chk() { local r=$S/p4s_$2.out; cmp -s $G/$1_$2.out $r && echo "$1 seed $2: SAME BYTES as p4s_$2" || echo "$1 seed $2: DIFFERENT from p4s_$2"; }
mark one2; play one2 30001 $H1 $(( ${#C[@]} / 2 )); chk one2 30001
mark one4; play one4 30001 $(echo ${C[*]} | tr ' ' ,) ${#C[@]}; chk one4 30001
mark two; t0=$(date +%s); play two 30001 $H1 $(( ${#C[@]} / 2 )) & a=$!; play two 30002 $H2 $(( ${#C[@]} / 2 )) & b=$!; wait $a $b
echo "two: wall $(( $(date +%s) - t0 )) s for 1000 games"; chk two 30001; chk two 30002
mark end; kill $sm; touch $G/stop; wait $sv
awk '/^---/{if(n) printf "%s: card mem max %d MiB, use mean %.0f%%\n", k, mx, u/n; k=$2; n=0; mx=0; u=0; next} {m=$1+0; if(m>mx) mx=m; gsub(/[ %]/,"",$3); u+=$3; n++}' $G/smi.txt

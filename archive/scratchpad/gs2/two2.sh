#!/bin/bash
# data agent 2026-11-23: two flight jobs on one card with one shared f32 copy of the weights (CUDA IPC, G2048_GPUW) and
# GPUCHUNK=2^17 per client. Live src + runs/data_gpushare_fastgpu.patch (luck_gs2), live player.conf, 200 games of pool_start.
# A ref1: one job, 4 cores, default chunk, own weights (bytes reference for seed 30001, speed baseline)
# B ref2: the same for seed 30002
# C one17: one job, 4 cores, chunk 2^17, shared weights (bytes = A)
# D two17: two jobs at once, 2 cores each, chunk 2^17, shared weights, seeds 30001 and 30002 (bytes = A and B)
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gs2; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=$P/luck_gs2
C=($(python3 -c "import os; print(' '.join(map(str, sorted(os.sched_getaffinity(0)))))")); ALL=$(echo ${C[*]} | tr ' ' ,)
H1=$(echo ${C[@]:0:$((${#C[@]}/2))} | tr ' ' ,); H2=$(echo ${C[@]:$((${#C[@]}/2))} | tr ' ' ,)
nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader -l 2 > $P/smi.txt & sm=$!
mark() { echo "--- $1 $(date +%s)" >> $P/smi.txt; }
play() { local t0=$(date +%s.%N); RAYON_NUM_THREADS=$4 taskset -c $3 bash runs/player.sh 200 $2 $P/$1_$2.out $S/pool_start.bin > $P/$1_$2.txt 2>&1
  echo "$1 seed $2: $(echo "$(date +%s.%N) - $t0" | bc | cut -d. -f1) s on cpus $3; $(grep -h 'GPUW\|gpuflight:' $P/$1_$2.log 2>/dev/null | head -1 | cut -c1-140)"; }
same() { cmp -s $P/$1.out $P/$2.out && echo "$1 = $2: SAME BYTES" || echo "$1 against $2: DIFFERENT"; }
mark ref; play ref 30001 $ALL ${#C[@]}; play ref 30002 $ALL ${#C[@]}
rm -f $P/h $P/stop; $P/repr_gpushare servenet /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin $P/h $P/stop & sv=$!
for i in $(seq 900); do [ -f $P/h ] && break; sleep 0.2; done; [ -f $P/h ] || { echo "no handle"; kill $sv $sm; exit 1; }
export G2048_GPUW=$P/h G2048_GPUCHUNK=131072 G2048_GPUWAIT=120
mark one17; play one17 30001 $ALL ${#C[@]}; same one17_30001 ref_30001
mark two17; t0=$(date +%s); play two17 30001 $H1 $((${#C[@]}/2)) & a=$!; play two17 30002 $H2 $((${#C[@]}/2)) & b=$!; wait $a $b
echo "two17: wall $(( $(date +%s) - t0 )) s for 400 games"; same two17_30001 ref_30001; same two17_30002 ref_30002
mark end; kill $sm; touch $P/stop; wait $sv
awk '/^---/{if(n) printf "%s: card mem max %d MiB, use mean %.0f%%\n", k, mx, u/n; k=$2; n=0; mx=0; u=0; next} {m=$1+0; if(m>mx) mx=m; gsub(/[ %]/,"",$2); u+=$2+0; n++}' FS=, $P/smi.txt

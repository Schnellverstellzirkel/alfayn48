#!/bin/bash
# smtchk2.sh (architecture agent, 2026-11-24): the SMT-sibling form of smtchk (smtchk's job got cpus 4-7, so its T0 and T1 were on two
# cores). Here T0 and T1 are siblings of one core of the job (topology thread_siblings_list). Client A = live conf, 500 games of
# split28672 seed 51 (the same games in every run, so the rates are paired); B = seed 52, 3,000 games, started 100 s before A.
# S1 A on T0+T1 | S2 A on T0, T1 idle | S3 A on T0, spin at nice 0 on T1 | S4 A on T0, B on T1 | S5 A on T0+T1, spin at nice 10 on T0+T1
# | S6 = S1 again. CPU time of A per run (user+sys).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN PLAYER_DROP; P=$M/pools/own/split28672.bin
CPUS=$(taskset -pc $$ | awk -F': ' '{print $2}'); T0=$(echo $CPUS | tr ',-' '  ' | awk '{print $1}')
T1=$(cat /sys/devices/system/cpu/cpu$T0/topology/thread_siblings_list | tr ',-' '  ' | awk -v t=$T0 '{for (i = 1; i <= NF; i++) if ($i != t) print $i}' | head -1)
taskset -c $T1 true 2>/dev/null || { echo "sibling $T1 of $T0 is not in this job's cpus ($CPUS)"; exit 3; }
echo "job cpus $CPUS, T0 $T0, sibling T1 $T1, start $(date +%H:%M:%S)"
spin() { local nv=$1; shift; for c in "$@"; do nice -n $nv taskset -c $c bash -c 'while :; do :; done' & echo $! >> $N/smt2_spin.pids; done; }
unspin() { [ -f $N/smt2_spin.pids ] && kill $(cat $N/smt2_spin.pids) 2>/dev/null; rm -f $N/smt2_spin.pids; }
bstart() { taskset -c $1 bash runs/player.sh 3000 52 $N/smt2_B.out $P > /dev/null 2>&1 & BP=$!; sleep 100; }
bstop() { pkill -P $BP 2>/dev/null; kill $BP 2>/dev/null; sleep 2; for p in $(pgrep -f "smt2_B.out"); do kill $p 2>/dev/null; done; wait $BP 2>/dev/null; }
arun() { local tag=$1 cpus=$2; local t0=$(date +%s); /usr/bin/time -f "%U %S" -o $N/smt2_$tag.tm taskset -c $cpus bash runs/player.sh 500 51 $N/smt2_$tag.out $P > /dev/null 2>&1
  local pl=$(grep -o '[0-9.]* s since the GPU was ready' $N/smt2_$tag.log | head -1 | cut -d' ' -f1)
  echo "$tag: wall $(( $(date +%s) - t0 )) s, play $pl s, $(awk -v p=$pl 'BEGIN{printf "%.0f", 500 * 3600 / p}') games/h, cpu $(awk '{printf "%.0f", $1 + $2}' $N/smt2_$tag.tm) s | $(grep -o 'the server busy [0-9.]* s' $N/smt2_$tag.log | head -1)"; }
arun S1 $T0,$T1
arun S2 $T0
spin 0 $T1; arun S3 $T0; unspin
bstart $T1; arun S4 $T0; bstop
spin 10 $T0 $T1; arun S5 $T0,$T1; unspin
arun S6 $T0,$T1
for t in S2 S3 S4 S5 S6; do cmp -s $N/smt2_S1.out $N/smt2_$t.out && echo "$t same bytes as S1" || echo "$t DIFFERENT from S1"; done
echo "slot exit $(date +%H:%M)"

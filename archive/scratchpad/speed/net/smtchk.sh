#!/bin/bash
# smtchk.sh (architecture agent, 2026-11-24, coordinator 11:57): can card clients share one core (2 SMT threads) with each other
# or with a CPU job at nice 10? One planner job of 1 core (its 2 threads T0 T1). Client A = live conf, 500 games of split28672 seed 51
# (bytes against the first 500 lines of tv.out are not comparable, so A's runs are compared with each other). Rate = games per hour
# over "s since the GPU was ready" (play time, load excluded). B = background client, 3,000 games of seed 52, started 100 s before A
# and killed by PID after A ends. Burner = two spin loops at nice 10 on T0 and T1.
# R1 A on T0,T1 | R2 A on T0 only | R3 A on T0,T1 + burner | R4 A + B on T0,T1 | R5 A + B on T0,T1 + burner | R6 = R1 again
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN PLAYER_DROP; P=$M/pools/own/split28672.bin
CPUS=$(taskset -pc $$ | awk -F': ' '{print $2}'); T0=$(echo $CPUS | tr ',-' '  ' | awk '{print $1}'); T1=$(echo $CPUS | tr ',-' '  ' | awk '{print $NF}')
echo "job cpus $CPUS (T0 $T0, T1 $T1), start $(date +%H:%M:%S)"
burn() { for c in $T0 $T1; do nice -n 10 taskset -c $c bash -c 'while :; do :; done' & echo $! >> $N/smt_burn.pids; done; }
unburn() { [ -f $N/smt_burn.pids ] && kill $(cat $N/smt_burn.pids) 2>/dev/null; rm -f $N/smt_burn.pids; }
bstart() { taskset -c $T0,$T1 bash runs/player.sh 3000 52 $N/smt_B.out $P > /dev/null 2>&1 & BP=$!; sleep 100; }
bstop() { pkill -P $BP 2>/dev/null; kill $BP 2>/dev/null; sleep 2; for p in $(pgrep -f "smt_B.out"); do kill $p 2>/dev/null; done; wait $BP 2>/dev/null; }
arun() { local tag=$1 cpus=$2; local t0=$(date +%s); taskset -c $cpus bash runs/player.sh 500 51 $N/smt_$tag.out $P > /dev/null 2>&1
  local pl=$(grep -o '[0-9.]* s since the GPU was ready' $N/smt_$tag.log | head -1 | cut -d' ' -f1)
  echo "$tag: wall $(( $(date +%s) - t0 )) s, play $pl s, $(awk -v p=$pl 'BEGIN{printf "%.0f", 500 * 3600 / p}') games/h | load avg $(cut -d' ' -f1 /proc/loadavg) | $(grep -o 'the server busy [0-9.]* s' $N/smt_$tag.log | head -1)"; }
arun R1 $T0,$T1
arun R2 $T0
burn; arun R3 $T0,$T1; unburn
bstart; arun R4 $T0,$T1; bstop
bstart; burn; arun R5 $T0,$T1; unburn; bstop
arun R6 $T0,$T1
for t in R2 R3 R4 R5 R6; do cmp -s $N/smt_R1.out $N/smt_$t.out && echo "$t same bytes as R1" || echo "$t DIFFERENT from R1"; done
echo "slot exit $(date +%H:%M)"

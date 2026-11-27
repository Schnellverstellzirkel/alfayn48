#!/bin/bash
# cpustall.sh RUNS: the CPU path (3-ply with --fold, 16 games of the pool, one core) RUNS times; per run: wall, user, the time the
# threads were runnable but not running (run delay from /proc/PID/task/*/schedstat), switches, faults, and the busy CPU time of
# the whole machine during the run
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
for i in $(seq 1 ${1:-6}); do
  st0=$(awk '/^cpu /{print $2+$3+$4+$7+$8}' /proc/stat)
  /usr/bin/time -f "%e wall %U user %S sys %w vcs %c ics %R minflt %F majflt" -o $N/cs_$i.time target_speed/release/luck $M/nets/j11_ema_f94.bin 8x6 16 3 3 --pool $M/pools/leaf_f94_16384.bin --fold --out $N/cs_$i.out > $N/cs_$i.log 2>&1 &
  tp=$!; sleep 0.5; P=$(pgrep -P $tp luck | head -1); declare -A rd=()
  while kill -0 $tp 2>/dev/null; do for f in /proc/$P/task/*/schedstat; do [ -r $f ] || continue; t=${f%/schedstat}; t=${t##*/}; v=$(cut -d' ' -f2 $f 2>/dev/null); [ -n "$v" ] && rd[$t]=$v; done; sleep 1; done
  s=0; for v in "${rd[@]}"; do s=$(( s + v )); done
  st1=$(awk '/^cpu /{print $2+$3+$4+$7+$8}' /proc/stat)
  echo "run $i: $(tail -1 $N/cs_$i.time) | run delay $(( s / 1000000 )) ms over ${#rd[@]} threads | machine busy $(( (st1 - st0) / 100 )) CPU s | $(md5sum < $N/cs_$i.out | cut -c1-12)"
done

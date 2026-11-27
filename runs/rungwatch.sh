#!/bin/bash
# Score the moving average of a trainer on the last part of the road every time the trainer rewrites it: 1-ply and
# 3-ply from the pool of arrival boards at tile sum 31744 (pools/f94_3ply_31744.bin, 3,686 boards, same seed every
# time, luck-adjusted). Baselines on this pool: f94 68.13% and 74.61%, f154 68.28% and 74.78%. One line per score in
# eval/joint_arrival.txt, the rate of each rung in eval/joint_arrival_detail.txt. Stops when the planner job JOB is no
# longer running.
# Memory: a score needs 3 to 4 GB for 4 minutes. The trainer's own scoring (runs/emawatch.sh, up to 7.5 GB) reacts
# to the same file at the same time, and the two together ran the machine out of memory on 2026-11-11. So this
# script first waits for the line of the same fold count in eval/joint.txt (or 15 minutes), and before each run it
# waits until 9 GB are available (up to 20 minutes, then it gives the run up). The planner job is declared at 1 GB.
# RW_NOWAIT=1 in the environment: the trainer has no scoring of its own, do not wait for its line.
# The table rule comes from the environment (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP).
# Usage: rungwatch.sh FILE TAG JOB
cd /home/amipo/workspace/Glass-of-water/g2048
F=$1; TAG=$2; JOB=$3; P=/mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin
avail() { awk '/MemAvailable/ {print int($2 / 1048576)}' /proc/meminfo; }
last=${4:-0}
while python3 runs/q.py status | grep -q "^  $JOB .*up "; do
  m=$(stat -c %Y "$F" 2>/dev/null || echo 0)
  if [ "$m" != "$last" ] && [ "$m" != 0 ]; then
    last=$m; n=$(cat "$F.n" 2>/dev/null)
    if [ -z "$RW_NOWAIT" ]; then w=0; until grep -q "^$TAG moving average.*, $n folds " eval/joint.txt || [ $w -ge 30 ]; do sleep 30; w=$((w + 1)); done; fi
    for ply in 1 3; do
      w=0; until [ "$(avail)" -ge 9 ] || [ $w -ge 40 ]; do sleep 30; w=$((w + 1)); done
      if [ "$(avail)" -lt 9 ]; then echo "$(date +%H:%M:%S) $n folds, ply $ply: no score, $(avail) GB available"; continue; fi
      o=eval/luck_rw_${TAG}_p$ply.txt
      target/release/luck "$F" 8x6 3686 7 $ply --pool $P --lazy --out $o > /dev/null 2>&1 || continue
      echo "$TAG, $n folds | ply $ply | $(python3 runs/luckfit.py $o --line)" >> eval/joint_arrival.txt
      { echo "== $TAG, $n folds, ply $ply"; python3 runs/rungs.py $o; } >> eval/joint_arrival_detail.txt
    done
    tail -n 2 eval/joint_arrival.txt
  fi
  sleep 60
done
echo "$JOB is no longer running: $(date)"

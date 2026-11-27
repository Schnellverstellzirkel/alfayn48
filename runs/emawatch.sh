#!/bin/bash
# Score the moving average of a trainer (train_gpu with G2048_EMA) every time the trainer rewrites it: 1-ply from POOL,
# GAMES games with the same seed every time, luck-adjusted (src/bin/luck.rs, runs/luckfit.py, MATH.md Lemma 117: about
# 8 times fewer games than a plain count for the same error). One line in eval/joint.txt. Stops when the trainer's
# launcher PID is gone.
# The table rule comes from the environment (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP).
# Usage: emawatch.sh FILE PID POOL GAMES LABEL
cd /home/amipo/workspace/Glass-of-water/g2048
F=$1; PID=$2; POOL=$3; GAMES=$4; LABEL=$5
last=$(stat -c %Y "$F" 2>/dev/null || echo 0)
while kill -0 "$PID" 2>/dev/null; do
  sleep 30
  m=$(stat -c %Y "$F" 2>/dev/null || echo 0)
  [ "$m" = "$last" ] && continue
  last=$m
  a=$(awk '/MemAvailable/ {print int($2 / 1048576)}' /proc/meminfo)
  if [ "${a:-0}" -lt 12 ]; then echo "$(date +%H:%M:%S) no score: $a GB of memory available"; continue; fi   # the scorer loads the whole network (8 GB for 15 tables)
  n=$(cat "$F.n" 2>/dev/null)
  o=runs/emawatch_$(basename "$F" .bin).txt
  nice -n 5 target/release/luck "$F" 8x6 "$GAMES" 7 1 --pool "$POOL" --out $o > /dev/null 2>&1
  line=$(python3 runs/luckfit.py $o --line 2>&1 | tail -n 1)
  echo "$LABEL, $n folds | $line" >> eval/joint.txt
  echo "$(date +%H:%M:%S) $n folds: ${line: -150}"
done

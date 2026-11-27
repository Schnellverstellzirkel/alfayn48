#!/bin/bash
# Score the moving average of a trainer at the depth that is played: 3-ply from POOL, GAMES games with seed 7 (the
# games of eval/luck_j11f94_pool3_s7.txt, f94 67.10%), luck-adjusted with the band weights of that run. One line in
# eval/joint3.txt per new average, and the agreement of the direct values with the search (src/bin/resid.rs) on two
# bands of the middle game. Stops when the trainer's launcher PID is gone. Table rule from the environment.
# Usage: emawatch3.sh FILE PID POOL GAMES LABEL
cd /home/amipo/workspace/Glass-of-water/g2048
F=$1; PID=$2; POOL=$3; GAMES=$4; LABEL=$5
last=$(stat -c %Y "$F" 2>/dev/null || echo 0)
while kill -0 "$PID" 2>/dev/null; do
  sleep 30
  m=$(stat -c %Y "$F" 2>/dev/null || echo 0)
  [ "$m" = "$last" ] && continue
  last=$m
  a=$(awk '/MemAvailable/ {print int($2 / 1048576)}' /proc/meminfo)
  if [ "${a:-0}" -lt 12 ]; then echo "$(date +%H:%M:%S) no 3-ply score: $a GB of memory available"; continue; fi
  n=$(cat "$F.n" 2>/dev/null); S=$F.score3; cp "$F" "$S"     # a frozen copy: the run takes minutes
  o=runs/emawatch3_$(basename "$F" .bin).txt
  nice -n 5 target/release/luck "$S" 8x6 "$GAMES" 7 3 --pool "$POOL" --out $o > /dev/null 2>&1
  line=$(python3 runs/luckfit.py $o --fit eval/luck_j11f94_pool3_s7.txt --line 2>&1 | tail -n 1)
  r1=$(nice -n 5 target/release/resid "$S" 8x6 /mnt/steamlibrary/g2048math/pools/trace_f94_3ply_16384.bin 2000 20480 24576 2>/dev/null | tail -n 1 | sed 's/.*off the path/off the path/' | cut -c1-40)
  # keep the average with the best 3-ply score so far (the trainer overwrites its average every save)
  sc=$(echo "$line" | sed -n 's/^32768 \([0-9.]*\)%.*/\1/p'); bf=${F%.bin}_best3.bin
  if [ -n "$sc" ] && python3 -c "import sys; sys.exit(0 if float('$sc') > float(open('$bf.score').read()) else 1)" 2>/dev/null || [ ! -f "$bf.score" ]; then
    [ -n "$sc" ] && { mv "$S" "$bf"; echo "$sc" > "$bf.score"; echo "$n" > "$bf.n"; }
  fi
  rm -f "$S"
  echo "$LABEL, $n folds | 3-ply | $line | $r1" >> eval/joint3.txt
  echo "$(date +%H:%M:%S) $n folds: ${line:0:60} | $r1"
done

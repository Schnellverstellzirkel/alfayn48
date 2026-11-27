#!/bin/bash
# One GPU evaluation like ge.sh, but it waits for 1400 MiB of free GPU memory and retries a failed run.
# Usage: ge2.sh TAG WEIGHTS PLY GAMES [--pool FILE] [--stopwin] [--deathv X] [--wink K] [--seed S]
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
TAG=$1; W=$2; PLY=$3; N=$4; shift 4
for try in $(seq 1 240); do
  if [ "$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -n 1)" -ge 1400 ]; then
    if flock -s $L target/release/gpu_eval $W 2 $PLY $N --tag $TAG "$@" 2>/dev/null >> eval/gpu_eval.txt; then grep "^gpu_eval $TAG " eval/gpu_eval.txt | tail -n 1; exit 0; fi
  fi
  sleep 30
done
echo "ge2: $TAG failed"; exit 1

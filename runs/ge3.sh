#!/bin/bash
# One GPU evaluation for a 3-stage file, one try. It needs 1750 MiB of free GPU memory (the file alone is 1611 MiB).
# Exit 0 = done, 1 = not enough memory or the run failed. Called by geq3.sh under the queue lock.
# Usage: ge3.sh TAG WEIGHTS PLY GAMES [--pool FILE] [--stopwin] [--deathv X] [--wink K] [--seed S]
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
TAG=$1; W=$2; PLY=$3; N=$4; shift 4
[ -f "$W" ] || { echo "ge3: $W is missing"; exit 2; }
NEED=1750; case " $* " in *" --pool "*) NEED=1250;; esac
[ "$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -n 1)" -ge $NEED ] || exit 1
flock -s $L target/release/gpu_eval $W 3 $PLY $N --tag $TAG "$@" 2>/dev/null >> eval/gpu_eval.txt || exit 1
grep "^gpu_eval $TAG " eval/gpu_eval.txt | tail -n 1

#!/bin/bash
# One GPU evaluation (src/bin/gpu_eval.rs), result line appended to eval/gpu_eval.txt.
# Usage: ge.sh TAG WEIGHTS PLY GAMES [--pool FILE] [--stopwin] [--deathv X] [--wink K] [--seed S]
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
TAG=$1; W=$2; PLY=$3; N=$4; shift 4
flock -s $L target/release/gpu_eval $W 2 $PLY $N --tag $TAG "$@" 2>/dev/null >> eval/gpu_eval.txt
tail -n 1 eval/gpu_eval.txt

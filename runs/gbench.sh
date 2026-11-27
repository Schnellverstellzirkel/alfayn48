#!/bin/bash
# GPU random-lookup ceiling (src/bin/gbench.rs). Usage: gbench.sh "LOG THREADS K MODE [BLOCK HOT HOTSH MAXREG GROUP GSTRIDE]" ...
# The rounds are set so that one launch does about 4e9 lookups.
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
for cfg in "$@"; do
  set -- $cfg; LOG=$1; TH=$2; K=$3; MODE=$4; BLOCK=${5:-128}; HOT=${6:-0}; HOTSH=${7:-2}; MR=${8:-0}; GR=${9:-1}; GS=${10:-1}
  IT=$(( 4000000000 / (TH * K) ))
  flock -s $L target/release/gbench $LOG $TH $IT $K $MODE $BLOCK $HOT $HOTSH $MR $GR $GS 2>&1 | grep -v "^nvrtc\|warning\|^ *\^\|^$\|Remark"
done

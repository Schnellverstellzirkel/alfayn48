#!/bin/bash
# Copy weights/NAME.bin to the big disk after each save of a running trainer, in K slots used in turn.
# Usage: collect.sh NAME K TRAINER_PID
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; NAME=$1; K=$2; PID=$3
last=$(stat -c %Y weights/$NAME.bin); i=0
while kill -0 $PID 2>/dev/null; do
  sleep 20
  m=$(stat -c %Y weights/$NAME.bin)
  if [ "$m" != "$last" ]; then
    sleep 8
    cp weights/$NAME.bin $N/nets/${NAME}_tail_$((i % K)).bin
    echo "$(date +%H:%M:%S) save $i -> ${NAME}_tail_$((i % K)).bin" >> runs/collect_$NAME.log
    i=$((i + 1)); last=$m
  fi
done

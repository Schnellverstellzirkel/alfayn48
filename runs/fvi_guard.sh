#!/bin/bash
# One distillation run with an automatic stop: if the live conversion in 360 to 420 s is below 10% the trainer is
# stopped. Usage: fvi_guard.sh NAME RATE_PER_WEIGHT SECONDS SNAPS [VAR=VALUE ...]   (teacher: combo_w64b, 4096 games)
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math
NAME=$1; RATE=$2; SECS=$3; SNAPS=$4; shift 4
runs/fvi.sh $NAME $N/combo_w64b.bin $RATE $SECS $SNAPS 4096 "$@" &
W=$!
( until [ "$(tail -n 1 runs/$NAME.log 2>/dev/null | cut -d, -f1 | grep -E '^[0-9]+$' || echo 0)" -ge 425 ]; do sleep 10; kill -0 $W 2>/dev/null || exit; done
  R=$(python3 runs/liverate.py runs/$NAME.log 60 | awk '/ 360-    420 s/ { print int($(NF - 4)) }')
  echo "guard: rate in 360 to 420 s is ${R}%" >> eval/${NAME}_live.txt
  if [ "${R:-0}" -lt 10 ]; then P=$(ps -eo pid,args | awk -v n=$NAME '$2 == "target/release/train_gpu" && $3 == n { print $1 }'); [ -n "$P" ] && kill $P; echo "guard: stopped $NAME" >> eval/${NAME}_live.txt; fi ) &
wait $W
python3 runs/liverate.py runs/$NAME.log 60 | tail -n 50 >> eval/${NAME}_live.txt

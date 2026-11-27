#!/bin/bash
# Queue of GPU evaluations for 3-stage files. It waits for 1750 MiB of free GPU memory OUTSIDE the queue lock, so a
# 3-stage evaluation that cannot fit never blocks the 2-stage evaluations (2026-11-10: the first version held the lock
# for 11 minutes while it retried a run that could not fit). It gives up after 24 hours or if the file is missing.
# With --pool the evaluator loads only the two late tables when every pool board holds a 16384 (all pools in use do),
# so 1250 MiB are enough.
cd /home/amipo/workspace/Glass-of-water/g2048
NEED=1750; case " $* " in *" --pool "*) NEED=1250;; esac
for try in $(seq 1 2880); do
  if [ "$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -n 1)" -ge $NEED ]; then
    flock runs/geq.lock runs/ge3.sh "$@"; rc=$?
    [ $rc = 0 ] && exit 0
    [ $rc = 2 ] && exit 2
  fi
  sleep 30
done
echo "geq3: $1 gave up"; exit 1

#!/bin/bash
# The GPU is shared with other tools of the user (an image generator held 4.9 to 6.1 GB on 2026-11-10 from 19:22).
# Wait until the GPU has room for the 11-table joint run (5220 MiB) and the machine has 8 GB of memory available,
# for three checks in a row (one minute), then start the run and its moving average. If the trainer ends within ten minutes
# (no room after all), go back to waiting.
# Usage: joint_wait.sh [NEED_MIB] [VAR=VALUE ...]      (the VAR=VALUE go to joint.sh, for example ATOMIC=1)
cd /home/amipo/workspace/Glass-of-water/g2048
NEED=${1:-5500}; shift
S=24576,28672,30720,31744,32256,32512,32768; T=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
while true; do
  ok=0
  while [ $ok -lt 3 ]; do
    f=$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -n 1)
    a=$(awk '/MemAvailable/ {print int($2 / 1048576)}' /proc/meminfo)
    if [ "${f:-0}" -ge "$NEED" ] && [ "${a:-0}" -ge 8 ]; then ok=$((ok + 1)); else ok=0; fi
    sleep 20
  done
  echo "room on the GPU: $(date), $f MiB free, $a GB of memory available"
  t0=$(date +%s)
  runs/joint.sh j11 11 $S 3 $T 2044 0.00015625 1000000 /mnt/steamlibrary/g2048math/pools/train16k_s9001_16384.bin "$@" &
  JP=$!
  G2048_SUMSPLIT=$S G2048_TIGHT=3 G2048_TMAP=$T python3 runs/jointavg.py j11 $JP 11 2 8 3 /mnt/steamlibrary/g2048math/pools/combo_w64b_16384.bin 13969 >> runs/jointavg_j11.log 2>&1 &
  AP=$!
  wait $JP
  echo "trainer ended: $(date)"; tail -n 2 runs/j11.log | cut -c1-200
  wait $AP
  [ $(( $(date +%s) - t0 )) -ge 600 ] && break
done

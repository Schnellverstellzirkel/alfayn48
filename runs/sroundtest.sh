#!/bin/bash
# Check of the stochastic rounding of float32 updates (train_gpu G2048_SROUND, kernels/td.cu `sround`): the late table
# of a 2-stage network is trained for SECS seconds at a low RATE in three modes from the same start: float32 with
# round-to-nearest, float32 with stochastic rounding, and 64-bit weights (the reference). For each mode it prints the
# net change of the late table per billion positions. Deletes its own files at the end.
# Usage: sroundtest.sh [RATE] [SECS]
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock; M=/mnt/steamlibrary/g2048math
RATE=${1:-0.000015625}; SECS=${2:-40}; START=$M/nets/s2oi_p2_avg8.bin
for mode in nearest sround w64; do
  cp $START weights/srt.bin; rm -f runs/srt.csv runs/srt.log
  case $mode in nearest) X="G2048_NOP=1";; sround) X="G2048_SROUND=1";; w64) X="G2048_W64=1";; esac
  env $X G2048_NET=8x6 G2048_STAGES=2 G2048_ALPHA2=$RATE G2048_RESTART=1 G2048_POOLFILE=$M/pools/train16k_s9001_16384.bin \
    G2048_ENDWIN=1 G2048_LATEONLY=1 G2048_SAVE_EVERY=100000 \
    flock -s $L target/release/train_gpu srt $SECS 65536 0.000000000001 1 > runs/srt.log 2>&1
  python3 - "$mode" "$START" <<'PY'
import sys, numpy as np
mode, start = sys.argv[1], sys.argv[2]
T = 8 * 16**6
a = np.memmap(start, dtype=np.float32, mode='r'); w = np.memmap('weights/srt.bin', dtype=np.float32, mode='r')
rows = [l.split(',') for l in open('runs/srt.csv') if l[0].isdigit()]
moves = int(rows[-1][1]); sp = sum(float(r[9]) for r in rows[2:]) / max(len(rows) - 2, 1)
x = a[T:2*T].astype(np.float64); y = w[T:2*T].astype(np.float64); d = y - x; ch = d != 0
print(f"{mode:8s} | {moves/1e9:6.2f} G positions at {sp:5.2f} M per second | weights changed {int(ch.sum()):9d} | net change {d.sum():12.1f} | per G positions {d.sum()/(moves/1e9):10.1f} | sum of |change| per G {np.abs(d).sum()/(moves/1e9):12.1f} | early table untouched {bool(np.array_equal(a[:T], w[:T]))}")
PY
done
grep -c 'error' runs/srt.log; rm -v -- weights/srt.bin runs/srt.csv runs/srt.log

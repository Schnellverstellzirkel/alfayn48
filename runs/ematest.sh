#!/bin/bash
# Check of the trainer's moving average (train_gpu G2048_EMA) on a copy of bt_b (4 tables): two short runs, then the
# average file is compared with the weights before and after (journal 2026-11-11). Deletes its own files at the end.
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock; M=/mnt/steamlibrary/g2048math; E=$M/nets/emat_ema.bin
# Usage: ematest.sh [VAR=VALUE]      (for example G2048_LOWDIGIT=55555555: the same check through the device layout)
EXTRA=$1
cp $M/nets/bt_b.bin weights/emat.bin; rm -f $E $E.n runs/emat.csv
run() {
  env $EXTRA G2048_NET=8x6 G2048_STAGES=4 G2048_SUMSPLIT=30720 G2048_TIGHT=3 G2048_ALPHA2=0.00015625 G2048_RESTART=1 \
    G2048_POOLFILE=$M/pools/train16k_s9001_16384.bin G2048_POOLCROSS=1 G2048_ENDWIN=1 G2048_LATEONLY=1 \
    G2048_EMA=$E G2048_EMA_FIRST=2 G2048_EMA_EVERY=5 G2048_EMA_WINDOW=4 G2048_EMA_SAVE=15 G2048_SAVE_EVERY=20 $EXTRA \
    flock -s $L target/release/train_gpu emat $1 65536 0.000000000001 1 2>&1 | grep -v "^[0-9]*,[0-9]"
}
run 45 | grep -v "nvrtc\|pragma\|\^\|Remark\|warning\|float best\|^$"; echo "folds after run 1: $(cat $E.n)"
run 20 | grep -v "nvrtc\|pragma\|\^\|Remark\|warning\|float best\|^$"; echo "folds after run 2: $(cat $E.n)"
python3 - <<PY
import numpy as np
T = 8 * 16**6
a = np.memmap('$M/nets/bt_b.bin', dtype=np.float32, mode='r'); w = np.memmap('weights/emat.bin', dtype=np.float32, mode='r'); e = np.memmap('$E', dtype=np.float32, mode='r')
print('sizes', a.size // T, w.size // T, e.size // T, 'tables')
for t in range(4):
    x, y, z = a[t*T:(t+1)*T], w[t*T:(t+1)*T], e[t*T:(t+1)*T]
    print(f'table {t}: average == start {bool(np.array_equal(x, z))} | weights changed {int((x != y).sum())} | mean |end - start| {float(np.abs(y - x).mean()):.5f} | mean |average - end| {float(np.abs(z - y).mean()):.5f} | mean |average - start| {float(np.abs(z - x).mean()):.5f}')
PY
rm -v -- weights/emat.bin $E $E.n runs/emat.csv

#!/bin/bash
# winP (networks agent 2026-11-23 02:35): f94 mapped onto the win scale table by table (slope within tile sums, table 8 flat), no passes
# (--eta 0): on our held-out games it beats every Monte Carlo pass (405.9k against 407.6k after 3). Table 1 = 1e6.
set -e
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TDWIN=1000000 G2048_TDWINMC=1 G2048_TDWINAFF=1 G2048_TDCOW=1 G2048_TDLOAD=0,1,2,3,4,5,6,7,8,9,10
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/winP_f94.bin --tables 0,2,3,4,5,6,7,8,9,10 --lo 0 --hi 65536 --eta 0 --epochs 1 $(ls /mnt/steamlibrary/g2048math/traces/r4_s300*.bin | grep -v s30003) m:/mnt/steamlibrary/g2048math/traces/r4_s30003.bin | grep -v "afterstates outside\|mcbias"
python3 -c "
import numpy as np; TL = 8 << 24; w = np.memmap('/mnt/steamlibrary/g2048math/nets/winP_f94.bin', dtype=np.float32, mode='r+'); w[TL:2*TL] = np.float32(1e6/64); w.flush(); print('table 1 set to 1e6')"

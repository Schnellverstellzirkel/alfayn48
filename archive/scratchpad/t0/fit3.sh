#!/bin/bash
# networks agent 2026-11-23 01:50: whole win nets with promotion (G2048_TDWINAFF=1: each trained table first mapped onto the win scale by
# the least-squares line of the 0/1e6 target on f94's value, then Monte Carlo passes). The first build (winA, wt0) left unvisited weights
# on the points scale (wt0's table 0 held-out rms 423.7k, above the 421k no-skill floor) and was deleted unplayed.
# winAa: all tables 0 and 2 to 10 from our own rung-4 games (12 files from empty, held out r4_s30003).
# wt0a: winAa with table 0 refitted on macroxue d8 whole games (862) plus 172 of ours (a sixth), held out whole_s30003. Table 1 = 1e6 in both.
# The table-0 effect is wt0a against winAa; winAa against f94 is the whole-net change (x19x lost 6).
set -e
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TDWIN=1000000 G2048_TDWINMC=1 G2048_TDWINAFF=1 G2048_TDCOW=1 G2048_TDLOAD=0,1,2,3,4,5,6,7,8,9,10
TD=/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace
$TD /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/winAa_f94.bin --tables 0,2,3,4,5,6,7,8,9,10 --lo 0 --hi 65536 --eta 0.01 --epochs 3 $(ls /mnt/steamlibrary/g2048math/traces/r4_s300*.bin | grep -v s30003) m:/mnt/steamlibrary/g2048math/traces/r4_s30003.bin | grep -v "afterstates outside\|mcbias"
$TD /mnt/steamlibrary/g2048math/nets/winAa_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/wt0a_f94.bin --tables 0 --lo 0 --hi 65536 --eta 0.01 --epochs 3 $(ls /mnt/steamlibrary/g2048math/macroxue/run/mx_d8_*.bin) /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t0/ours.bin m:/mnt/steamlibrary/g2048math/traces/whole_s30003.bin | grep -v "afterstates outside\|mcbias"
python3 -c "
import numpy as np; TL = 8 << 24
for f in ('/mnt/steamlibrary/g2048math/nets/wt0a_f94.bin', '/mnt/steamlibrary/g2048math/nets/winAa_f94.bin'):
    w = np.memmap(f, dtype=np.float32, mode='r+'); w[TL:2*TL] = np.float32(1e6/64); w.flush()
print('table 1 set to 1e6 in wt0a and winAa')"

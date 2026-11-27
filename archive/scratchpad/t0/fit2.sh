#!/bin/bash
# wt0 (networks agent 2026-11-23, coordinator: layout knowledge from the start, master mix with a sixth ours): a whole win net.
# A: the Monte Carlo win target on tables 2 to 10 from our own rung-4 games (as win1o). B: on A, table 0 (the game before 16384) with the
# same target from macroxue d8 whole games (862) plus 172 of ours (whole_s30004, a sixth), held out whole_s30003. Then table 1 set to 1e6.
# winA is kept as its own arm (coordinator: A alone is a whole-network change, x19x lost 6), level-matched at 16384 after the fit.
# All tables estimate 1e6 x P(32768), so the 16384 seam is level by construction (checked after with vmoves).
set -e
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export G2048_TDWIN=1000000 G2048_TDWINMC=1 G2048_TDCOW=1 G2048_TDLOAD=0,1,2,3,4,5,6,7,8,9,10
TD=/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace
$TD /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/winA_f94.bin --tables 2,3,4,5,6,7,8,9,10 --lo 16384 --hi 65536 --eta 0.01 --epochs 3 $(ls /mnt/steamlibrary/g2048math/traces/r4_s300*.bin | grep -v s30003) m:/mnt/steamlibrary/g2048math/traces/r4_s30003.bin | grep -v "afterstates outside\|mcbias"
$TD /mnt/steamlibrary/g2048math/nets/winA_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/wt0_f94.bin --tables 0 --lo 0 --hi 65536 --eta 0.01 --epochs 3 $(ls /mnt/steamlibrary/g2048math/macroxue/run/mx_d8_*.bin) /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t0/ours.bin m:/mnt/steamlibrary/g2048math/traces/whole_s30003.bin | grep -v "afterstates outside\|mcbias"
python3 -c "
import numpy as np; TL = 8 << 24; [(lambda w: (w.__setitem__(slice(TL, 2*TL), np.float32(1e6/64)), w.flush()))(np.memmap(f, dtype=np.float32, mode='r+')) for f in ('/mnt/steamlibrary/g2048math/nets/wt0_f94.bin', '/mnt/steamlibrary/g2048math/nets/winA_f94.bin')]; print('table 1 set to 1e6 in wt0 and winA')"

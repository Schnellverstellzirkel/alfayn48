#!/bin/bash
# win1o (networks agent 2026-11-22 19:15, after A: each player wins only on its own plan): the Monte Carlo win target on our own rung-4 games
# only (no macroxue d8 block games), tables 2 to 10 from f94, held out r4_s30003; then w6o = f94 + its tables 6 to 10 + table 1 at 1e6; win1o deleted
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=1,2,3,4,5,6,7,8,9,10
export G2048_TDWIN=1000000 G2048_TDWINMC=1 G2048_TDCOW=1
OURS="$(ls /mnt/steamlibrary/g2048math/traces/r4_s300*.bin | grep -v s30003) m:/mnt/steamlibrary/g2048math/traces/r4_s30003.bin"
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/win1o_f94.bin --tables 2,3,4,5,6,7,8,9,10 --lo 16384 --hi 65536 --eta 0.01 --epochs 3 $OURS | grep -v "afterstates outside\|mcbias" || exit 1
python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mkmix.py /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin /mnt/steamlibrary/g2048math/nets/win1o_f94.bin /mnt/steamlibrary/g2048math/nets/w6o_f94.bin 6,7,8,9,10 1000000 1 0 - && rm /mnt/steamlibrary/g2048math/nets/win1o_f94.bin

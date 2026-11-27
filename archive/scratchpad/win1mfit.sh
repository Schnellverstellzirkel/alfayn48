#!/bin/bash
# blk2c.sh (networks agent 2026-11-22, THEORY 9.57: after the arrival, own games beat forced or filtered ones, master games as good):
# win1m (Monte Carlo form, G2048_TDWINMC=1: every record of a won game targets 1e6, of a lost game 0): the win target (G2048_TDWIN=1e6: 1e6 on the last afterstate of a won game, 0 when dead, no rewards) on all post-arrival tables 2 to 10, the same data as blk2c, so the only seam is the 16384 arrival (raising there costs nothing, 9.57)
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=1,2,3,4,5,6,7,8,9,10
T=/mnt/steamlibrary/g2048math/traces
OURS="$T/r4_s30001.bin $T/r4_s30002.bin m:$T/r4_s30003.bin m:/mnt/steamlibrary/g2048math/tech_open/off0.trace"
F="$(ls /mnt/steamlibrary/g2048math/macroxue/run/mx_d8_*.bin)"
G2048_TDWIN=1000000 G2048_TDWINMC=1 /mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/win1m_f94.bin --tables 2,3,4,5,6,7,8,9,10 --lo 16384 --hi 65536 --eta 0.01 --epochs 3 --mcbias $F $OURS | grep -v "afterstates outside"

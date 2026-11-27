#!/bin/bash
# blk1.sh (networks agent 2026-11-21): block-state fine-tune of f94 per THEORY 9.46. Tables 2 to 10 (read only with a 16384) from their weights;
# record games (d3, d4, d8), A's block arms (blkopen5, blkforce) and about a sixth of ours (r4_s30001, r4_s30002); 3 passes, eta 0.01.
# Measured only (m:): our r4_s30003 games and A's off0 baseline, for the bias report.
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=1,2,3,4,5,6,7,8,9,10
F=""; for f in /mnt/steamlibrary/g2048math/macroxue/run/mx_d*.bin; do F="$F $f"; done
F="$F /mnt/steamlibrary/g2048math/traces/blkopen5_c0.bin /mnt/steamlibrary/g2048math/traces/blkopen5_c1.bin /mnt/steamlibrary/g2048math/traces/blkforce_c0.bin /mnt/steamlibrary/g2048math/traces/blkforce_c1.bin /mnt/steamlibrary/g2048math/traces/r4_s30001.bin /mnt/steamlibrary/g2048math/traces/r4_s30002.bin"
F="$F m:/mnt/steamlibrary/g2048math/traces/r4_s30003.bin m:/mnt/steamlibrary/g2048math/tech_open/off0.trace"
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /mnt/steamlibrary/g2048math/nets/blk1_f94.bin --tables 2,3,4,5,6,7,8,9,10 --lo 16384 --hi 65536 --eta 0.01 --epochs 3 --mcbias --h1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab_ho.bin --h2 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/h2.txt $F | grep -v "afterstates outside"

#!/bin/bash
# ts1r gate 1 (networks agent 2026-11-23): tdalt on held-out r4_s30003, against cls/alt2_f94.txt (f94, same trace)
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_NETSHARE=0
/mnt/steamlibrary/g2048math/tgt_net/release/tdalt /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ts/ts1r_f94.bin 8x6 /mnt/steamlibrary/g2048math/traces/r4_s30003.bin

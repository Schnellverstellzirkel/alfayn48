#!/bin/bash
# data agent 2026-11-25: count every advised uni6x state per family (no search, no files). The 168.3M of DATA.md was the conversion
# check count, not the table: the pool dump passed 886M states by family 47 of 114.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
RESID_NOSEARCH=1 /usr/bin/time -f "%e s %M KB" target/release/repr_resid /mnt/steamlibrary/g2048math/blk/uni6x 1 1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/resid_none.bin

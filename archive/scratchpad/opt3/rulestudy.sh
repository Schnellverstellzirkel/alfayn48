#!/bin/bash
# data agent 2026-11-25: uni6x rule study. A uniform hash sample of 1 state in 80,000 of the 32.27B advised uni6x states (about 400k),
# CPU search at the live depth rule; every searched state written as 14 bytes (board, mask, legal, search move, out, family, layer).
# Which features predict "search outside the mask"? RSS about 1 GB.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
RESID_ALL=1 RESID_SAMPLE=80000 /usr/bin/time -f "%e s %M KB" target/release/repr_resid2 /mnt/steamlibrary/g2048math/blk/uni6x 1 1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/rulestudy.bin

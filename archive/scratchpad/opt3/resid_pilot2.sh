#!/bin/bash
# data agent 2026-11-25: uni6x residual store (domain 1 = every advised uni6x state).
# (1) pilot: every layer, one block of 4096 indices in 512 (about 330k states): CPU search at the live depth rule, exception share,
#     ms a search; the same boards as a luck pool (u6pool/pilot_000.bin) for architecture's G2048_BLIST=3 live run.
# (2) every advised state as luck pool files of 2M boards (u6pool/u6_NNN.bin, about 85 files, 1.35 GB on /), no search.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
RESID_POOL=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6pool/pilot /usr/bin/time -f "%e s %M KB" target/release/repr_resid /mnt/steamlibrary/g2048math/blk/uni6x 1 512 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/resid_pilot.bin
echo "=== full pool"
RESID_NOSEARCH=1 RESID_POOL=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6pool/u6 /usr/bin/time -f "%e s %M KB" target/release/repr_resid /mnt/steamlibrary/g2048math/blk/uni6x 1 1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/resid_none.bin
df -h / | tail -1

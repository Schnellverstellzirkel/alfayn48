#!/bin/bash
# data agent 2026-11-25: free12 decisions of real play, ours (r4) and the record standalone (rerd + reree)
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
/usr/bin/time -f "%e s %M KB" python3 f12trace.py /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12k_rec.npz /mnt/steamlibrary/g2048math/techA/recdisp/rerd_0.trace /mnt/steamlibrary/g2048math/techA/recdisp/rerd_1.trace /mnt/steamlibrary/g2048math/techA/recdisp/reree_0.trace /mnt/steamlibrary/g2048math/techA/recdisp/reree_1.trace /mnt/steamlibrary/g2048math/techA/recdisp/reree_2.trace /mnt/steamlibrary/g2048math/techA/recdisp/reree_3.trace
/usr/bin/time -f "%e s %M KB" python3 f12trace.py /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12k_r4.npz /mnt/steamlibrary/g2048math/traces/r4_s300*.bin

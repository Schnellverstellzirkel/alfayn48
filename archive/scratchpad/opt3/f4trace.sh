#!/bin/bash
# data agent 2026-11-25: 4442f_2048 stage decisions (walls 16384 8192 4096, no 2048 yet) of real play, ours (r4) and the record standalone, and the held-out coverage
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
export F_TOP=14,13,12
/usr/bin/time -f "%e s %M KB" python3 f12trace.py /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f4k_rec.npz /mnt/steamlibrary/g2048math/techA/recdisp/rerd_0.trace /mnt/steamlibrary/g2048math/techA/recdisp/rerd_1.trace /mnt/steamlibrary/g2048math/techA/recdisp/reree_0.trace /mnt/steamlibrary/g2048math/techA/recdisp/reree_1.trace /mnt/steamlibrary/g2048math/techA/recdisp/reree_2.trace /mnt/steamlibrary/g2048math/techA/recdisp/reree_3.trace
/usr/bin/time -f "%e s %M KB" python3 f12trace.py /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f4k_r4.npz /mnt/steamlibrary/g2048math/traces/r4_s300*.bin
OMP_NUM_THREADS=1 python3 f12cov.py real /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f4k_r4.npz /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f4k_rec.npz

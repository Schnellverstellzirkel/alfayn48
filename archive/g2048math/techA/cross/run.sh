#!/bin/bash
# cross/run.sh: the record standalone at its README batch settings (time ratio 2.1, 4 threads a game, spawn 4 at 0.1), 2 games
# side by side, from 100 of our r4 30720 arrivals (side A) and 100 of its own (side B, rerd 24 + reree 76), interleaved.
# Resumable: a worker skips the games already in its out file.
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/recapp; export PYTHONPATH=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/recstub OMP_NUM_THREADS=4
for w in 0 1; do touch /mnt/steamlibrary/g2048math/techA/cross/cross_w$w.out; python3 /mnt/steamlibrary/g2048math/techA/cross/rec_cross.py /mnt/steamlibrary/g2048math/techA/cross/lines_w$w.bin /mnt/steamlibrary/g2048math/techA/cross/meta_w$w.txt /mnt/steamlibrary/g2048math/techA/cross/cross_w$w.out 2.1 4 30720 > /mnt/steamlibrary/g2048math/techA/cross/cross_w$w.log 2>&1 & done; wait
echo "cross done" >> /mnt/steamlibrary/g2048math/techA/cross/cross_w0.log

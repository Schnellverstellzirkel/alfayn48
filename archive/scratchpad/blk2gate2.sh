#!/bin/bash
# wait for the blk2 file refit (qrun 1565846) and for gblk1 (its f94 arm), then the blk2 play gates
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qwait.sh 1565846 741063 > /dev/null 2>&1
ls -l /mnt/steamlibrary/g2048math/nets/blk2a_f94.bin /mnt/steamlibrary/g2048math/nets/blk2b_f94.bin || exit 1
bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gblk.sh blk2a blk2b

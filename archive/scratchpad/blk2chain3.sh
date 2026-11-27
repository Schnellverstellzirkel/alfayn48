#!/bin/bash
# networks agent 2026-11-22: the block fits (one job), then the play gates of blk2a, blk2b, blk2c after gblk1 (its f94 arm)
cd /home/amipo/workspace/Glass-of-water/g2048; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 4 12 --value 52 -- bash $S/blk2fit.sh > $S/blk2fit2.txt 2>&1 || exit 1
for n in blk2a blk2b blk2c; do ls -l /mnt/steamlibrary/g2048math/nets/${n}_f94.bin || exit 1; done
runs/qwait.sh 741063 > /dev/null 2>&1
bash $S/gblk.sh blk2a blk2b blk2c

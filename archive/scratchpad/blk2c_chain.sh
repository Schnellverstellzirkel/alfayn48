#!/bin/bash
# after the blk2a/blk2b refit (qrun 1565846) ends, one heavy CPU job: the blk2c fit
cd /home/amipo/workspace/Glass-of-water/g2048; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qwait.sh 1565846 > /dev/null 2>&1
runs/qrun.sh net 4 8 --value 50 -- bash $S/blk2c.sh > $S/blk2c.txt 2>&1

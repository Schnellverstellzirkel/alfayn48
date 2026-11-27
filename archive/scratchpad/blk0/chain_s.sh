#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh net 2 9 --value 56 -- bash $S/blk0/fit_s.sh > $S/blk0/fit_s.txt 2>&1
grep -q "wrote" $S/blk0/fit_s.txt || { echo "fit failed"; tail -3 $S/blk0/fit_s.txt; exit 1; }
runs/qrun.sh net 1 3 --value 56 -- python3 $S/blk0/mkshift.py /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin $S/blk0/blk0s_raw.bin $S/blk0/fit_s.txt $S/blk0/blk0s_f94.bin
rm -f $S/blk0/blk0s_raw.bin
runs/qrun.sh net 2 12 --gpu 6800 --value 58 -- bash $S/blk0/screen_arm.sh blk0s > $S/blk0/screen_s.txt 2>&1
cat $S/blk0/screen_s.txt

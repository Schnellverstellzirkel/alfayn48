#!/bin/bash
# blk0m chain (networks agent 2026-11-23): fit with the margin, tdalt on held-out d8 and r4, then the screen only if the
# played move is the 1-ply argmax on at least 55% of our held-out boards and 44% of the d8 ones (f94: 60.8% and 45.4%; blk0b 43.7% and 40.3%)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
runs/qrun.sh net 2 14 --value 57 -- bash -c "bash $S/blk0/fit_m.sh > $S/blk0/fit_m.txt 2>&1; G2048_NETSHARE=0 /mnt/steamlibrary/g2048math/tgt_net/release/tdalt $S/blk0/blk0m_f94.bin 8x6 /mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n90001.bin > $S/blk0/alt_m_d8.txt; G2048_NETSHARE=0 /mnt/steamlibrary/g2048math/tgt_net/release/tdalt $S/blk0/blk0m_f94.bin 8x6 /mnt/steamlibrary/g2048math/traces/r4_s30003.bin > $S/blk0/alt_m_r4.txt"
grep "margin\|epoch 3:\|wrote" $S/blk0/fit_m.txt | cut -c1-200; grep "all\|table  0" $S/blk0/alt_m_d8.txt $S/blk0/alt_m_r4.txt | cut -c1-220
a4=$(grep "all" $S/blk0/alt_m_r4.txt | grep -o "argmax *[0-9.]*" | grep -o "[0-9.]*$"); a8=$(grep "all" $S/blk0/alt_m_d8.txt | grep -o "argmax *[0-9.]*" | grep -o "[0-9.]*$")
echo "argmax r4 $a4 d8 $a8"
python3 -c "import sys; sys.exit(0 if float('$a4')>=55 and float('$a8')>=44 else 1)" || { echo "tdalt gate failed: no screen"; exit 0; }
runs/qrun.sh net 2 12 --gpu 6800 --value 58 -- bash $S/blk0/screen_arm.sh blk0m > $S/blk0/screen_m.txt 2>&1; cat $S/blk0/screen_m.txt

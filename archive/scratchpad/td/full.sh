#!/bin/bash
# data agent: the block-state TD mix with compact weights from the coded traces, 3 epochs: wall time and memory.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; . runs/player.conf; export G2048_SUMSPLIT G2048_TIGHT G2048_TMAP G2048_TDCOMPACT=1
F="$(ls $M/macroxue/run/mx_d*.rt2 | grep -v probe) $M/traces/blkopen5_c0.rt2 $M/traces/blkopen5_c1.rt2 $M/traces/blkforce_c0.rt2 $M/traces/r4_s30001.rt2 $M/traces/r4_s30002.rt2 $M/traces/r4_s30003.rt2 $M/traces/r4_s30004.rt2"
echo "$(echo $F | wc -w) coded traces, $(du -cb $F | tail -1 | cut -f1) bytes"
/usr/bin/time -f "full wall %e s, max RSS %M KB, user %U sys %S" $S/td/tdtrace_c $M/nets/j11_ema_f94.bin 8x6 $S/td/out_full.bin --tables 2,3,4,5,6,7,8,9,10 --lo 16384 --hi 65536 --eta 0.003 --epochs 3 --seed 1 $F 2>&1 | grep -vE "^tdtrace \|   table|table +[0-9]+:" 
rm -f $S/td/out_full.bin

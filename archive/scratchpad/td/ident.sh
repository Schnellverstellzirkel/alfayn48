#!/bin/bash
# data agent: compact TD weights against the dense ones, one thread, 1 epoch, small set: OUT md5 and report lines.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; . runs/player.conf; export G2048_SUMSPLIT G2048_TIGHT G2048_TMAP RAYON_NUM_THREADS=1 G2048_TDLOAD=3
A="$M/nets/j11_ema_f94.bin 8x6"; X="--tables 2,5 --lo 16384 --hi 24576 --eta 0.01 --epochs 1 --seed 7 $M/traces/blkforce_c0.bin $M/traces/r4_s30001.bin"
/usr/bin/time -f "dense wall %e max RSS %M KB" $S/td/tdtrace_c $A $S/td/out_dense.bin $X > $S/td/i_dense.txt 2>&1
G2048_TDCOMPACT=1 /usr/bin/time -f "compact wall %e max RSS %M KB" $S/td/tdtrace_c $A $S/td/out_compact.bin $X > $S/td/i_compact.txt 2>&1
tail -1 $S/td/i_dense.txt; tail -1 $S/td/i_compact.txt
diff <(grep -E "held-out|records" $S/td/i_dense.txt | sed 's/ | [0-9]* s$//') <(grep -E "held-out|records" $S/td/i_compact.txt | sed 's/ | [0-9]* s$//') && echo "report lines equal"
md5sum $S/td/out_dense.bin $S/td/out_compact.bin; cmp $S/td/out_dense.bin $S/td/out_compact.bin && echo "OUT SAME BYTES"
rm -f $S/td/out_dense.bin $S/td/out_compact.bin

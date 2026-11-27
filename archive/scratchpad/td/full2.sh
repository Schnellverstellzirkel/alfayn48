#!/bin/bash
# data agent: (1) G2048_TDCOW against dense, one thread, small set (OUT md5); (2) the block-state mix from the coded
# traces, 3 epochs, --mcbias, with G2048_TDCOW and with G2048_TDCOMPACT: wall time and memory.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; . runs/player.conf; export G2048_SUMSPLIT G2048_TIGHT G2048_TMAP
A="$M/nets/j11_ema_f94.bin 8x6"; X="--tables 2,5 --lo 16384 --hi 24576 --eta 0.01 --epochs 1 --seed 7 $M/traces/blkforce_c0.bin $M/traces/r4_s30001.bin"
RAYON_NUM_THREADS=1 G2048_TDLOAD=3 G2048_TDCOW=1 $S/td/tdtrace_c $A $S/td/out_cow.bin $X > $S/td/i_cow.txt 2>&1
echo "cow small: $(md5sum < $S/td/out_cow.bin | cut -c1-32) (dense and compact gave 9f0ed969931932398c7605b2f2e5e1e6)"; rm -f $S/td/out_cow.bin
F="$(ls $M/macroxue/run/mx_d*.rt2) $M/traces/blkopen5_c0.rt2 $M/traces/blkopen5_c1.rt2 $M/traces/blkforce_c0.rt2 $M/traces/r4_s3000[1-4].rt2"
echo "$(echo $F | wc -w) coded traces, $(du -cb $F | tail -1 | cut -f1) bytes"
for m in COW COMPACT; do
  env G2048_TD$m=1 /usr/bin/time -f "$m: wall %e s, max RSS %M KB, user %U sys %S" $S/td/tdtrace_c $A $S/td/out_full.bin --tables 2,3,4,5,6,7,8,9,10 --lo 16384 --hi 65536 --eta 0.003 --epochs 3 --seed 1 --mcbias $F > $S/td/full_$m.txt 2>&1
  grep -E "games,|compact weights|held-out TD error|wrote|wall" $S/td/full_$m.txt | cut -c1-200; md5sum < $S/td/out_full.bin | cut -c1-32; rm -f $S/td/out_full.bin
done

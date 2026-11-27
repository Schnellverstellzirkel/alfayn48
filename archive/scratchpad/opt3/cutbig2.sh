#!/bin/bash
# data agent 2026-11-25 (cutbig2: with the visit file OUT.w for band cuts): larger mask cuts for the store misses that architecture measured from empty (uni8q 0.57 a game, uni6x 0.78):
# more arrivals at a shallower depth per arrival (cut C's bands: depth past 2^-17 per arrival added 0.07%).
# uni8q (after sq8y): all 5,567 arrivals at 31744, floor 2^-29.5 (2^-17.0 per arrival). uni6x (after sq8y, uni8q, st11k): 569 arrivals at 30720 (1 in 10), floor 2^-27 (2^-17.8 per arrival).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; M=/mnt/steamlibrary/g2048math; cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=$M/nets/j11_ema_f94.bin RAYON_NUM_THREADS=2
echo "== uni8q from all arrivals"; env CLOS_FIRST=$M/blkz/sq8y CLOS_FLOOR=29.5 CLOS_MASKDUMP=$S/u8m_D.bin:29.5 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem $M/blkz/uni8q $S/u8_entry.bin 100000 | grep -v "^  earlier"
python3 $S/mask9c.py $S/u8m_D.bin 29.5 $S/u8m_D.mask9 && rm $S/u8m_D.bin
echo "== uni6x from 569 arrivals"; env CLOS_FIRST=$M/blkz/sq8y,$M/blkz/uni8q,$M/blkz/st11k CLOS_SAMPLE=10 CLOS_FLOOR=27 CLOS_MASKDUMP=$S/u6m_D.bin:27 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem $M/blkz/uni6x $S/u6_entry.bin 100000 | grep -v "^  earlier"
python3 $S/mask9c.py $S/u6m_D.bin 27 $S/u6m_D.mask9 && rm $S/u6m_D.bin
df -h / | tail -1

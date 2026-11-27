#!/bin/bash
# runfix.sh (tech A, 2026-11-25): the record's 4442f form against our wall-row plan in the anonymous free model (mfq16), on our boards of
# 28672 to 31743 (q2_G_K.txt, oriented: 16384 on cell 0, 8192 on cell 1). B = row 0 fixed (cells 0 to 3), A = corner pair fixed (0, 1).
T=/mnt/steamlibrary/g2048math/techA; F=$T/loss/free; cd $T/src_t3 && CARGO_TARGET_DIR=$T/target cargo build --release --offline --bin mfq16 2>&1 | grep -E '^error|Finished' -A12 | head -30
kill -STOP 3957626 3957627 3957629 3957630 2>/dev/null
cd $F
for gk in $(echo ${SETS:-6_8,5_7,5_8,5_9} | tr , ' '); do G=${gk%_*}; K=${gk#*_}
  MFQ_FIX=0,1,2,3 $T/target/release/mfq16 $G $K q2_$gk.txt aB_$gk.txt 2>> fix.log
  MFQ_FIX=0,1 $T/target/release/mfq16 $G $K q2_$gk.txt aA_$gk.txt 2>> fix.log
  echo "set $gk done" >> fix.log
done
kill -CONT 3957626 3957627 3957629 3957630 2>/dev/null
echo all done >> fix.log

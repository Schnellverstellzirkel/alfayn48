#!/bin/bash
# gap11.sh END_HHMMSS: valorder_bench card mode on the dump of gap9 (bucket orders on the card, steps timed apart)
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; S=$(dirname $N)
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
l=$(left); [ $l -lt 30 ] && { echo "gap11: too short ($l s)" >> $N/deep.log; exit 0; }
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
timeout -s INT $l $S/crate_target/release/valorder_bench /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $N/leaves.dump 5 card > $N/vb11.log 2>&1; echo "vb11 exit $?" >> $N/vb11.log

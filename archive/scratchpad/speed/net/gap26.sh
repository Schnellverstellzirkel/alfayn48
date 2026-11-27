#!/bin/bash
# gap26.sh END_HHMMSS: the offline value-cache bench (about 3 minutes), then the slot is released
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
cd /home/amipo/workspace/Glass-of-water/g2048
l=$(left); if [ $l -gt 120 ]; then N2=$N; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
  export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  timeout -s INT $(( l - 10 )) $S/crate_target/release/valorder_bench /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $N/nodes_seq.dump 2 cache > $N/cache26.log 2>&1; echo "exit $? at $(date +%T)" >> $N/cache26.log
else echo "skipped ($l s left) at $(date +%T)" > $N/cache26.log; fi
echo "- Speed agent $(date +%H:%M): done with the slot, the GPU is yours. Thank you." >> JOURNAL.md

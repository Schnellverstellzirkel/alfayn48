#!/bin/bash
# gap10.sh END_HHMMSS: (1) valorder_bench on the dump of gap9 (forms, host orders, bucket order on the card);
# (2) the flight live (v7) against v9 (bucket order of the leaves, G2048_GPUSORT=16), rung 3 at --cprob 0.05, 64 games, 2 cores,
# in the order v7 v9 v9 v7, bytes against 820d5be8bd6d; (3) v9 with the profile
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; S=$(dirname $N); D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
l=$(left); [ $l -lt 30 ] && { echo "gap10: too short ($l s)" >> $N/deep.log; exit 0; }
( cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  timeout -s INT $l $S/crate_target/release/valorder_bench /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $N/leaves.dump 5 > $N/vb10.log 2>&1; echo "vb10 exit $?" >> $N/vb10.log )
for v in v7 v9 v9 v7 v9p; do l=$(left); [ $l -lt 50 ] && { echo "gap10: skipped $v ($l s left)" >> $N/deep.log; continue; }
  case $v in v7) B=/home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck; E=;; v9) B=$N/luck_v9; E=;; v9p) B=$N/luck_v9; E="G2048_GPUPROF=1";; esac
  env $E LUCK=$B PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh ${v}_$RANDOM 64 3 $D --gpuflight 256
done

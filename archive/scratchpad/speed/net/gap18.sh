#!/bin/bash
# gap18.sh END_HHMMSS: (1) v14 with the node dump (64 games, bytes); (2) the insert bench on the dump (forms q, p, c; sort keys);
# (3) v10 against v14 (centre bucket), order v10 v14 v14 v10, rung 3 at --cprob 0.05, 64 games, 2 cores
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; S=$(dirname $N); D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
rm -f $N/nodes.dump
G2048_NODEDUMP=$N/nodes.dump LUCK=$N/luck_v14 PLY=4 TMO=$(( $(left) < 80 ? $(left) : 80 )) $N/deep4.sh g18dump_$RANDOM 64 3 $D --gpuflight 256
l=$(left); if [ $l -gt 40 ]; then ( cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  timeout -s INT $l $S/crate_target/release/valorder_bench /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $N/nodes.dump 5 insert > $N/ib18.log 2>&1; echo "ib18 exit $?" >> $N/ib18.log ); fi
for v in v10 v14 v14 v10; do l=$(left); [ $l -lt 50 ] && { echo "gap18: skipped $v ($l s left)" >> $N/deep.log; continue; }
  case $v in v10) L=/home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck;; v14) L=$N/luck_v14;; esac
  LUCK=$L PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh g18${v}_$RANDOM 64 3 $D --gpuflight 256
done

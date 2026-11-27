#!/bin/bash
# gap9.sh END_HHMMSS: (1) the flight with the leaf dump and the profile (rung 3 at --cprob 0.05, 64 games, 2 cores), its bytes
# against 820d5be8bd6d; (2) valorder_bench on the dump: forms and orders of the value kernel, same bits checked
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; S=$(dirname $N); D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
rm -f $N/leaves.dump
[ $(left) -lt 60 ] && { echo "gap9: too short" >> $N/deep.log; exit 0; }
G2048_LEAFDUMP=$N/leaves.dump G2048_GPUPROF=1 LUCK=$S/crate_target/release/luck PLY=4 TMO=70 $N/deep4.sh dump9_$RANDOM 64 3 $D --gpuflight 256
l=$(left); [ $l -lt 30 ] && { echo "gap9: no time for the bench ($l s)" >> $N/deep.log; exit 0; }
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
timeout -s INT $l $S/crate_target/release/valorder_bench /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $N/leaves.dump 5 > $N/vb9.log 2>&1; echo "vb9 exit $?" >> $N/vb9.log

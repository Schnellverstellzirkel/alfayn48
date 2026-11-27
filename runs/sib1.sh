#!/bin/bash
# sibling updates (kernels/td.cu SIB): fine-tune the late stage of combo_w64b with and without them, same rate, same time
# Usage: sib1.sh NAME RATE_PER_WEIGHT SECONDS SNAPS [SIBMULT]   (no SIBMULT = control)
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; RATE=$2; SECS=$3; SNAPS=$4; SIB=$5
[ -f weights/$NAME.bin ] || cp /mnt/steamlibrary/g2048math/combo_w64b.bin weights/$NAME.bin
[ -n "$SIB" ] && export G2048_SIB=$SIB
G2048_NET=8x6 G2048_W64=1 G2048_STAGES=2 G2048_ALPHA2=$RATE G2048_RESTART=0.9 G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS 65536 0.000000000001 >> runs/$NAME.log 2>&1
for t in ${SNAPS//,/ }; do
  [ -f weights/${NAME}_t$t.bin ] && nice -n 15 target/release/eval weights/${NAME}_t$t.bin 8x6 2000 424242 1 --out eval/${NAME}_t$t.csv > eval/${NAME}_t$t.txt 2>/dev/null
  echo "$NAME t$t: $(tail -n 1 eval/${NAME}_t$t.txt | cut -c1-150)"
done

#!/bin/bash
# A run of the 11-table layout with a given restart pool and scores at 1-ply (eval/joint.txt) and at 3-ply
# (eval/joint3.txt, runs/emawatch3.sh). weights/NAME.bin must exist. As runs/jointp.sh otherwise.
# Usage: jointx.sh NAME RATE FOLD_SECONDS WINDOW_FOLDS NEED_MIB POOLFILE [VAR=VALUE ...]
cd /home/amipo/workspace/Glass-of-water/g2048
NAME=$1; RATE=$2; EV=$3; WIN=$4; NEED=$5; POOL=$6; shift 6; M=/mnt/steamlibrary/g2048math
S=24576,28672,30720,31744,32256,32512,32768; T=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
[ -f weights/$NAME.bin ] || { echo "weights/$NAME.bin is missing"; exit 1; }
[ -f "$POOL" ] || { echo "$POOL is missing"; exit 1; }
ok=0
while [ $ok -lt 3 ]; do
  f=$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -n 1)
  if [ "${f:-0}" -ge "$NEED" ]; then ok=$((ok + 1)); else ok=0; fi
  sleep 20
done
echo "room on the GPU: $(date), $f MiB free"
runs/joint.sh $NAME 11 $S 3 $T ${JMASK:-2044} $RATE 1000000 $POOL ATOMIC=1 \
  G2048_EMA=$M/nets/${NAME}_ema.bin G2048_EMA_FIRST=2 G2048_EMA_EVERY=$EV G2048_EMA_WINDOW=$WIN G2048_EMA_SAVE=1800 G2048_SAVE_EVERY=1800 "$@" &
JP=$!
G2048_SUMSPLIT=$S G2048_TIGHT=3 G2048_TMAP=$T runs/emawatch3.sh $M/nets/${NAME}_ema.bin $JP $M/pools/combo_w64b_16384.bin 512 "$NAME moving average (rate $RATE, window $WIN x $EV s)" >> runs/emawatch3_$NAME.log 2>&1 &
wait $JP
echo "trainer ended: $(date)"; tail -n 2 runs/$NAME.log | cut -c1-200
wait

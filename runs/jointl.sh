#!/bin/bash
# A training run on one window of the road with its own table layout (runs/joint.sh): every game starts from a board
# of POOLFILE (boards of arrival at the start of the window, made by `luck --dump`) or from a board on which a game
# crossed one of the SUMS, and ends at the 32768. weights/NAME.bin holds table 0 (never played), table 1 (boards with
# a 32768, frozen) and the tables of the window, and SUMS and TMAP describe the window only. Atomic updates, moving
# average kept by the trainer in nets/NAME_ema.bin (every 30 minutes). No scoring from the 16384 pool here: the file
# has no tables for the road before the window. Score it with runs/rungwatch.sh (set RW_NOWAIT=1 for it).
# It first waits until the GPU has NEED MiB free for one minute.
# Usage: jointl.sh NAME STAGES SUMS TMAP MASK RATE FOLD_SECONDS WINDOW_FOLDS NEED_MIB POOLFILE [VAR=VALUE ...]
cd /home/amipo/workspace/Glass-of-water/g2048
NAME=$1; ST=$2; S=$3; T=$4; MASK=$5; RATE=$6; EV=$7; WIN=$8; NEED=$9; POOL=${10}; shift 10
M=/mnt/steamlibrary/g2048math
[ -f weights/$NAME.bin ] || { echo "weights/$NAME.bin is missing"; exit 1; }
[ -f "$POOL" ] || { echo "$POOL is missing"; exit 1; }
ok=0
while [ $ok -lt 3 ]; do
  f=$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -n 1)
  if [ "${f:-0}" -ge "$NEED" ]; then ok=$((ok + 1)); else ok=0; fi
  sleep 20
done
echo "room on the GPU: $(date), $f MiB free"
runs/joint.sh $NAME $ST $S 3 $T $MASK $RATE 1000000 $POOL ATOMIC=1 \
  G2048_EMA=$M/nets/${NAME}_ema.bin G2048_EMA_FIRST=2 G2048_EMA_EVERY=$EV G2048_EMA_WINDOW=$WIN G2048_EMA_SAVE=1800 G2048_SAVE_EVERY=1800 "$@"
echo "trainer ended: $(date)"; tail -n 2 runs/$NAME.log | cut -c1-200

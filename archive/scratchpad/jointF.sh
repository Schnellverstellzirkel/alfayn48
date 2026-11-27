#!/bin/bash
# Joint training of the specialist late tables (MATH.md, table map). weights/NAME.bin must exist (runs/assemble.py):
# table 0 = early stage (kept in the host's memory, never played), table 1 = boards with a 32768 (frozen, read only as
# the target when a game ends at its 32768), the other tables as laid out by TMAP. Every game starts from a board of
# POOLFILE (boards at the first 16384) or from a board on which a game crossed one of the SUMS, and ends at the 32768.
# The tables whose bit is set in MASK learn at RATE, the others at 1e-12.
# Usage: joint.sh NAME STAGES SUMS TIGHT TMAP MASK RATE SECONDS POOLFILE [VAR=VALUE ...]
# ATOMIC=1 among the VAR=VALUE turns on atomic updates (26.3 against 23.2 M positions per second, journal 2026-11-11).
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; STAGES=$2; SUMS=$3; TIGHT=$4; TMAP=$5; MASK=$6; RATE=$7; SECS=$8; POOL=$9; shift 9
AT=0; for v in "$@"; do [ "$v" = ATOMIC=1 ] && AT=1; done
[ -f weights/$NAME.bin ] || { echo "weights/$NAME.bin is missing: assemble it first (runs/assemble.py)"; exit 1; }
env "$@" G2048_NET=8x6 G2048_STAGES=$STAGES G2048_SUMSPLIT=$SUMS G2048_TIGHT=$TIGHT G2048_TMAP=$TMAP G2048_A2MASK=$MASK G2048_ALPHA2=$RATE \
  G2048_RESTART=1 G2048_POOLFILE=$POOL G2048_POOLCROSS=1 G2048_ENDWIN=1 G2048_LATEONLY=1 \
  flock -s $L /mnt/steamlibrary/g2048math/tgt_net/release/train_gpu $NAME $SECS 65536 0.000000000001 $AT >> runs/$NAME.log 2>&1

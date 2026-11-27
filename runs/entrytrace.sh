#!/bin/bash
# runs/entrytrace.sh WEIGHTS POOL Y REPS PLY TRACE [extra luck args]: REPS games per board of POOL, stopped at the
# first board with a tile sum of Y + 256 or more, every board written to TRACE (luck --trace). Table rule from the
# environment. For runs/entrydeaths.py.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
W=$1; P=$2; Y=$3; REPS=$4; PLY=$5; TR=$6; shift 6
T=$(mktemp -d /tmp/entrytrace.XXXXXX)
N=$(python3 -c "import numpy as np; a=np.fromfile('$P',dtype=np.uint64); np.tile(a,$REPS).tofile('$T/p.bin'); print(len(a)*$REPS)")
target/release/luck "$W" 8x6 $N 11 $PLY --pool $T/p.bin --lazy --dump $((Y+256)) $T/arr.bin --out $T/o.txt --trace "$TR" "$@" | tail -1 | cut -c1-200
rm -rf "$T"

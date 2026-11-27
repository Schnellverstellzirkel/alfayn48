#!/bin/bash
# runs/entryrun.sh WEIGHTS TAG REPS PLY [extra luck args]: for every entry pool of runs/entrypool.py
# (pools/entry_<X>.bin and pools/entry_<X>_to<Y>.bin), REPS games per board with a PLY-ply search, stopped at the first
# board with a tile sum of Y + 256 or more (Y = the crossing the board stands before). One line per pool in
# eval/entry.txt: the share of the games that die before Y and before Y + 256. Table rule from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; W=$1; TAG=$2; REPS=$3; PLY=$4; shift 4
T=$(mktemp -d /tmp/entryrun.XXXXXX)
for X in 24576 28672 30720 31744; do for Y in 24576 28672 30720 31744; do
  if [ $X = $Y ]; then P=$M/pools/entry_$X.bin; else P=$M/pools/entry_${X}_to$Y.bin; fi
  python3 -c "import numpy as np,sys; a=np.fromfile('$P',dtype=np.uint64); np.tile(a,$REPS).tofile('$T/p.bin'); print(len(a)*$REPS)" > $T/n
  N=$(cat $T/n)
  target/release/luck "$W" 8x6 $N 11 $PLY --pool $T/p.bin --lazy --dump $((Y+256)) $T/arr.bin --out $T/o.txt "$@" > /dev/null || exit 1
  python3 - "$T/o.txt" $Y "$TAG" $X >> eval/entry.txt <<'PY'
import sys, math
f, Y, tag, X = sys.argv[1], int(sys.argv[2]), sys.argv[3], int(sys.argv[4])
fs = [float(l.split()[-1]) for l in open(f) if l.strip() and l[0].isdigit()]
n = len(fs); a = sum(1 for s in fs if s < Y); b = sum(1 for s in fs if s < Y + 256)
se = lambda k: 100 * math.sqrt(max(k, 1) * (n - k) / n) / n
print('%s | boards of the crossing %d played as the crossing %d | %d games | die before %d: %.2f%% +- %.2f | die before %d: %.2f%% +- %.2f' % (tag, X, Y, n, Y, 100 * a / n, se(a), Y + 256, 100 * b / n, se(b)))
PY
  tail -1 eval/entry.txt
done; done
rm -rf "$T"

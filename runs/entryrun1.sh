#!/bin/bash
# runs/entryrun1.sh WEIGHTS TAG REPS PLY X Y [extra luck args]: one cell of runs/entryrun.sh (boards of the crossing X
# played as the crossing Y), one line in eval/entry.txt. Table rule from the environment. TBTAGS adds solved frames.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; W=$1; TAG=$2; REPS=$3; PLY=$4; X=$5; Y=$6; shift 6
T=$(mktemp -d /tmp/entryrun.XXXXXX)
# TBFIRST="--tb SPEC:POLICY ..." in the environment: frames asked before those of TBTAGS.
# TBTAGS="f94 f94ch ..." in the environment: every solved frame of these tags is played (as runs/tbplay.sh does for f94)
TB=""; for tag in $TBTAGS; do for d in $M/tb/${tag}_*_g9_*.pol.done $M/tb/${tag}_*_g8_*.pol.done $M/tb/${tag}_*_g7_*.pol.done; do [ -f "$d" ] || continue; p=${d%.done}; n=$(basename $p .pol); s=runs/tbspec/${n#${tag}_}.txt; [ -f "$s" ] && TB="$TB --tb $s:$p"; done; done
if [ $X = $Y ]; then P=$M/pools/entry_$X.bin; else P=$M/pools/entry_${X}_to$Y.bin; fi
# EPOOL=file in the environment: another pool of boards standing before the crossing Y
[ -n "$EPOOL" ] && P=$EPOOL
N=$(python3 -c "import numpy as np; a=np.fromfile('$P',dtype=np.uint64); np.tile(a,$REPS).tofile('$T/p.bin'); print(len(a)*$REPS)")
target/release/luck "$W" 8x6 $N 11 $PLY --pool $T/p.bin --lazy --dump $((Y+256)) $T/arr.bin --out $T/o.txt $TBFIRST $TB "$@" > /dev/null || exit 1
python3 - "$T/o.txt" $Y "$TAG" $X >> eval/entry.txt <<'PY'
import sys, math
f, Y, tag, X = sys.argv[1], int(sys.argv[2]), sys.argv[3], int(sys.argv[4])
fs = [float(l.split()[-1]) for l in open(f) if l.strip() and l[0].isdigit()]
n = len(fs); a = sum(1 for s in fs if s < Y); b = sum(1 for s in fs if s < Y + 256)
se = lambda k: 100 * math.sqrt(max(k, 1) * (n - k) / n) / n
print('%s | boards of the crossing %d played as the crossing %d | %d games | die before %d: %.2f%% +- %.2f | die before %d: %.2f%% +- %.2f' % (tag, X, Y, n, Y, 100 * a / n, se(a), Y + 256, 100 * b / n, se(b)))
PY
tail -1 eval/entry.txt; rm -rf "$T"

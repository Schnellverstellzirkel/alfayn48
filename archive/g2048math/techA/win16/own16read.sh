#!/bin/bash
# own16read.sh DIR: an own16384 arm (seeds 1 and 3) against the cached live-conf bases: luckpair (paired, luck-adjusted and plain),
# every fire (dvfires.py) and the byte check.
W=/mnt/steamlibrary/g2048math/techA/win16; D=$W/$1; B=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_own16384_5930_
: > $D.base.cat; : > $D.arm.cat
for s in 1 3; do head -5930 $B$s.out >> $D.base.cat; for f in 0 1000 2000 3000 4000 5000; do cat $D/s${s}_$f.out >> $D.arm.cat; done; done
wc -l $D.base.cat $D.arm.cat
python3 /home/amipo/workspace/Glass-of-water/g2048/runs/luckpair.py $D.base.cat $D.arm.cat
cd $W && python3 dvfires.py $1 ${B}%s.out 1,3 > $D.fires.txt; tail -8 $D.fires.txt; echo "differ without a fire: $(grep -c DIFFERS $D.fires.txt)"

#!/bin/bash
# solve.sh K: solve A plus the ring subset K (arr_K.bin), probed on the ledger keys, then the exact ledger on all arrivals and on drop1's 9,617
SQ=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; O=$SQ/../opt3; T=/mnt/steamlibrary/g2048math/tgt_lean/release; k=$1
TR=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000
/usr/bin/time -f "%e s %M KB" $T/blkud 8 $O/listA_uni8q.bin --smin 32512 --min 1 --dup 10 --scap 32848 --u16 --arrin $SQ/ring/arr_$k.bin --probe $SQ/bracket/keys.u64 $SQ/ring/A_$k.bin 2>&1 | grep -E "^--arrin|^G = |^probe|solved| KB"
python3 -c "
import numpy as np
d=np.fromfile('$SQ/slope/A_drop1.bin',dtype=[('b','<u8'),('v','<f8')]); r=np.fromfile('$SQ/ring/A_$k.bin',dtype=[('b','<u8'),('v','<f8')])
r[np.isin(r['b'],d['b'])].tofile('$SQ/ring/A_${k}_on_drop1.bin')"
for f in A_$k A_${k}_on_drop1; do echo "-- ledger on $f"; $T/exitvis ledger2 $SQ/ring/$f.bin -- ${TR}_1.tr ${TR}_2.tr ${TR}_3.tr 2>&1 | grep -E "^12000 games|^all: " | cut -c1-300; done
rm -f $SQ/ring/A_${k}_on_drop1.bin; date +%H:%M > $SQ/ring/solve_$k.done

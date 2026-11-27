#!/bin/bash
# runs/speed_check_cprobkey.sh REF NEW [GAMES]: luck before and after runs/speed_apply_cprobkey.py (speed agent, 2026-11-18).
# 1. Without --cprob the two binaries write the same --out bytes (3-ply, and 5-ply at 0 or 1 empty cells).
# 2. With --cprob 0.2 the new binary writes the same bytes with 1 thread, with 2 threads and with 2 threads again.
#    The old binary is run the same way for information (it differs between 1 and 2 threads).
# The plain test of luck on late boards (lazy network, about 9 GB): run it through runs/qrun.sh speed 2 10.
REF=$1; NEW=$2; G=${3:-48}; M=/mnt/steamlibrary/g2048math; T=$(mktemp -d); bad=0
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
A="$M/nets/j11_ema_f94.bin 8x6 $G 3 3 --pool $M/pools/f94_3ply_31744.bin --lazy"
go() { th=$1; bin=$2; out=$3; shift 3; RAYON_NUM_THREADS=$th /usr/bin/time -f "%U" -o $T/time $bin $A --out $T/$out "$@" > /dev/null 2>&1; }
same() { if cmp -s $T/$1 $T/$2; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
go 2 $REF r0.out; go 2 $NEW n0.out; same r0.out n0.out "no --cprob, 3-ply: old and new"
go 2 $REF r1.out --plyempty 0:5,1:5; go 2 $NEW n1.out --plyempty 0:5,1:5; same r1.out n1.out "no --cprob, 5-ply at 0 or 1 empty cells: old and new"
P="--plyempty 0:5,1:5 --cprob 0.2"
go 1 $NEW n2.out $P; t1=$(cat $T/time); go 2 $NEW n3.out $P; go 2 $NEW n4.out $P
same n2.out n3.out "--cprob 0.2, new: 1 thread and 2 threads"; same n3.out n4.out "--cprob 0.2, new: 2 threads twice"
go 1 $REF r2.out $P; t0=$(cat $T/time); go 2 $REF r3.out $P
cmp -s $T/r2.out $T/r3.out && echo "info   --cprob 0.2, old: 1 thread and 2 threads give the same bytes on these games" || echo "info   --cprob 0.2, old: 1 thread and 2 threads give other bytes (the reason for the change)"
python3 - $T/r2.out $T/n2.out <<'PY'
import sys, numpy as np
a, b = np.loadtxt(sys.argv[1], ndmin=2), np.loadtxt(sys.argv[2], ndmin=2)
print("info   --cprob 0.2, old against new (1 thread): %d of %d games with another line, %d with another outcome" % ((np.abs(a - b) > 0).any(1).sum() if a.shape == b.shape else -1, len(a), (a[:, 0] != b[:, 0]).sum() if a.shape == b.shape else -1))
PY
echo "info   --cprob 0.2, CPU seconds with 1 thread: old $t0, new $t1"
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"

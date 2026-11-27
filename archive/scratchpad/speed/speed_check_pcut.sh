#!/bin/bash
# runs/speed_check_pcut.sh RAILS [GAMES]: rails --pcut P (runs/speed_apply_pcut.py, src/fastline.rs `ahead_pcut`).
# Speed agent, 2026-11-18. RAILS: the binary with the script applied. Run from the crate directory.
# 1. With P so small that nothing is cut (1e-300) the bytes are those of the exact look-ahead (no --pcut), for version 30,
#    version 31 with stages and the shapes reader (test tables made here), with and without --no4.
# 2. With a real P the bytes do not depend on the threads (1, 2 and 4), on the table of the cut look-ahead
#    (G2048_PCUT_NOTABLE=1 runs without it) or on the compiled copy of the leaf (--nospec).
# Default off: runs/speed_check30.sh and runs/speed_check_lshapes.sh against the binary before.
R=$1; G=${2:-6}; T=$(mktemp -d); bad=0
python3 -c "
import numpy as np; r = np.random.default_rng(13)
np.round(r.uniform(-300, 900, 4 * 131072), 3).astype('<f4').tofile('$T/l4'); np.round(r.uniform(-300, 900, 3 * 65536), 3).astype('<f4').tofile('$T/t3')"
same() { if cmp -s $T/$1 $T/$2; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
exact() { n=$1; shift; $R "$@" > $T/a.out 2>/dev/null; $R "$@" --pcut 1e-300 > $T/b.out 2>/dev/null; same a.out b.out "$n: P = 1e-300 gives the exact look-ahead: ${*:3}"; }
exact a $G 51 --v 30 --ahead 3 --no4 2
exact b $G 52 --v 30 --ahead 3
exact c $G 53 --v 30 --ahead 2 --when 6
exact d $((G/3+1)) 54 --v 30 --ahead 4 --no4 2
exact e $G 55 --v 31 --ltab $T/l4 --lstages 3,5,7 --ahead 3 --no4 2
exact f $G 56 --v 31 --ltab $T/t3 --lshapes lines,squares,L --ahead 3
free() { n=$1; shift; RAYON_NUM_THREADS=1 $R "$@" > $T/1.out 2>/dev/null; RAYON_NUM_THREADS=2 $R "$@" > $T/2.out 2>/dev/null; RAYON_NUM_THREADS=4 $R "$@" > $T/4.out 2>/dev/null
  G2048_PCUT_NOTABLE=1 RAYON_NUM_THREADS=2 $R "$@" > $T/n.out 2>/dev/null; RAYON_NUM_THREADS=2 $R "$@" --nospec > $T/g.out 2>/dev/null
  if cmp -s $T/1.out $T/2.out && cmp -s $T/1.out $T/4.out && cmp -s $T/1.out $T/n.out && cmp -s $T/1.out $T/g.out && [ -s $T/1.out ]; then echo "same   $n: 1, 2 and 4 threads, without the table, with --nospec: ${*:3}"; else echo "DIFF   $n: ${*:3}"; bad=1; fi; }
free g $G 61 --v 30 --ahead 4 --pcut 1e-2
free h $G 62 --v 30 --ahead 5 --pcut 3e-2
free i $((G/3+1)) 63 --v 30 --ahead 6 --pcut 1e-2
free j $G 64 --v 30 --ahead 4 --pcut 1e-3 --no4 3
free k $G 65 --v 31 --ltab $T/l4 --lstages 3,5,7 --ahead 4 --pcut 1e-2
free l $G 66 --v 31 --ltab $T/t3 --lshapes lines,squares,L --ahead 4 --pcut 1e-2
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"

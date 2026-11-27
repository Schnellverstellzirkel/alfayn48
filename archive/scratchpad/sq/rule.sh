#!/bin/bash
# the j <= k curve (MINI_GAPK=k: shift only when the lowest missing level j <= k, k - 1 one stage lower; the rest are stored), G=5 over exact
# G=4 (and exact G=3 for the chain); single shift and the three-stage 99.99% cut, 2-ply; the gap table; one MINI_GAPRULE=1 cut for reference
D=/mnt/steamlibrary/g2048math/lab_dump; M=/mnt/steamlibrary/g2048math/tgt_lean/release/minitail
P3=""; P4=""; P5=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
export RAYON_NUM_THREADS=2 MINI_GOALCELL=7
MINI_DUMP=$D/row1_g3x.bin $M 4 3 1 $P3 > /dev/null; MINI_DUMP=$D/row1_g4x.bin $M 4 4 1 $P4 > /dev/null
run() { echo "== $1"; shift; env "$@" MINI_PLAY=0 MINI_PLY=2 MINI_SHIFTREF=$D/row1_g4x.bin $M 4 5 1 $P5 2>&1 | grep "^play\|^prune\|^gaprule\|^gaptab\|^bags"; }
CUT="MINI_GAPFB=prune MINI_MASS=0.9999 MINI_MASS4=0.9999 MINI_MASS3=0.9999 MINI_REF2=$D/row1_g3x.bin"
run "k 4 (every gap shifted), single shift, with the gap table" MINI_GAPK=4 MINI_GAPTAB=1
for k in 3 2 1; do run "k $k, single shift" MINI_GAPK=$k; done
for k in 4 3 2 1; do run "k $k, 99.99% cut at three stages, exact values" MINI_GAPK=$k $CUT; done
run "rule 1 (j-1 holds at most one tile), 99.99% cut at three stages" MINI_GAPRULE=1 $CUT
rm -f $D/row1_g3x.bin $D/row1_g4x.bin

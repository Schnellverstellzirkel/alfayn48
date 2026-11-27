#!/bin/bash
# Speed of the GPU player (src/bin/gpu_eval.rs) at a given ply with bt_b from the pool: moves per second over the
# first SECS seconds of a cohort of GAMES games, per compile and block setting (journal 2026-11-11).
# Usage: gpueval_speed.sh PLY GAMES SECS "CDEF BLOCK SHARED" ...      (CDEF - for none)
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock; M=/mnt/steamlibrary/g2048math
PLY=$1; N=$2; SECS=$3; shift 3
for cfg in "$@"; do
  set -- $cfg; C=$1; B=${2:-128}; SH=${3:-0}
  [ "$C" = - ] && unset G2048_CDEF || export G2048_CDEF=$C
  G2048_BLOCK=$B G2048_SHARED=$SH G2048_SUMSPLIT=30720 G2048_TIGHT=3 flock -s $L timeout $SECS target/release/gpu_eval $M/nets/bt_b.bin 4 $PLY $N --pool $M/pools/combo_w64b_16384.bin --stopwin 2> runs/gpueval_speed.err > /dev/null
  r=$(grep -o 'regs/spill ([0-9, ]*)' runs/gpueval_speed.err)
  grep " s: " runs/gpueval_speed.err | tail -n 1 | awk -v p=$PLY -v n=$N -v c="$C block $B shared $SH $r" '{ t = $1; m = $(NF - 2); printf "gpu_eval %d-ply | %d games in the cohort | %.0f moves per second over the first %d s | %s\n", p, n, m * 1e6 / t, t, c }'
done

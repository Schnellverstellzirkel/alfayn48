#!/bin/bash
# runs/speed_bench_rails30.sh BINARY G3 G4 G5 [extra rails flags]: the standing benchmark of the rule player with the
# line scores (version 30) at 3, 4 and 5 tiles ahead with --no4 2, seed 9. G3, G4, G5: games at each depth (0 skips).
# One line per depth: wall time, CPU seconds per game (per thread: CPU time / games), games per second of this run.
# Per thread: `runs/qrun.sh speed 2 1 --smt -- runs/speed_bench_rails30.sh target/release/rails 48 12 4`
# Whole machine: `runs/qrun.sh speed 8 1 --quiet -- runs/speed_bench_rails30.sh target/release/rails 400 96 16`
# The table of results is in SPEED.md ("Rule player: standing benchmark").
B=$1; G=($2 $3 $4); shift 4; k=0
for A in 3 4 5; do n=${G[$k]}; k=$((k+1)); [ "$n" = 0 ] && continue
  o=$( { /usr/bin/time -f "%e %U" $B $n 9 --v 30 --ahead $A --no4 2 "$@" > /dev/null; } 2>&1 | tail -1 )
  echo "$A tiles ahead --no4 2: $n games, $o" | awk -v t="${RAYON_NUM_THREADS:-?}" '{ printf "v30, %s tiles ahead --no4 2 | %d games | %.2f s wall | %.3f CPU s per game | %.2f games per second on %s threads\n", $1, $6, $8, $9 / $6, $6 / $8, t }'
done

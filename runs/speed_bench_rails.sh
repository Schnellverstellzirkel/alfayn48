#!/bin/bash
# runs/speed_bench_rails.sh BINARY G3 G4 G5 [extra rails flags]: the standing benchmark of the rule player at its working
# depths (3, 4 and 5 tiles ahead with --no4 2), seed 9. G3, G4, G5: games at each depth (0 skips a depth).
# One line per depth: wall time, CPU seconds per game (per thread: CPU time / games), games per second of this run.
# Per thread: `runs/qrun.sh speed 2 1 --smt -- runs/speed_bench_rails.sh target/release/rails 48 24 12`
# Whole machine: `runs/qrun.sh speed 8 1 --quiet -- runs/speed_bench_rails.sh target/release/rails 800 400 100`
# The table of results and the factor since the morning of 2026-11-17 are in SPEED.md ("Rule player: standing benchmark").
B=$1; G=($2 $3 $4); shift 4; k=0
for A in 3 4 5; do n=${G[$k]}; k=$((k+1)); [ "$n" = 0 ] && continue
  o=$( { /usr/bin/time -f "%e %U" $B $n 9 --v 13 --ahead $A --no4 2 --w11 0 --margin 1000 "$@" > /dev/null; } 2>&1 | tail -1 )
  echo "$A tiles ahead --no4 2: $n games, $o" | awk -v t="${RAYON_NUM_THREADS:-?}" '{ printf "%s tiles ahead --no4 2 | %d games | %.2f s wall | %.3f CPU s per game | %.2f games per second on %s threads\n", $1, $6, $8, $9 / $6, $6 / $8, t }'
done

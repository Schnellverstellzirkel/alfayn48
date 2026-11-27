#!/bin/bash
# runs/speed_bench_lines.sh BINARY "FLAGS" G4 G5 G6: the standing benchmark of the rule player with line scores at the
# depths that matter (4, 5 and 6 tiles ahead with --no4 2), seed 9. FLAGS: "--v 30", or
# "--v 31 --ltab FILE --lstages 11,12,13". G4, G5, G6: games at each depth (0 skips a depth).
# One line per depth: wall time, CPU seconds per game (per thread: CPU time / games), games per second of this run.
# Per thread: `runs/qrun.sh speed 2 1 --smt -- runs/speed_bench_lines.sh target/release/rails "--v 30" 12 4 2`
# Whole machine: `runs/qrun.sh speed 8 1 --quiet -- runs/speed_bench_lines.sh target/release/rails "--v 30" 96 16 16`
# The table of results is in SPEED.md ("Rule player: standing benchmark").
B=$1; F=$2; G=($3 $4 $5); k=0
for A in 4 5 6; do n=${G[$k]}; k=$((k+1)); [ "${n:-0}" = 0 ] && continue
  o=$( { /usr/bin/time -f "%e %U" $B $n 9 $F --ahead $A --no4 2 > /dev/null; } 2>&1 | tail -1 )
  echo "$A $n $o" | awk -v t="${RAYON_NUM_THREADS:-?}" -v f="$(echo $F | cut -c1-40)" '{ printf "%s | %s tiles ahead --no4 2 | %d games | %.2f s wall | %.3f CPU s per game | %.3f games per second on %s threads\n", f, $1, $2, $3, $4 / $2, $2 / $3, t }'
done

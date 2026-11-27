#!/bin/bash
# runs/data_trcode.sh [MINUTES]: write the coded copy FILE.rt2 (G2048RT2, src/repr_trace.rs) next to every trace FILE.bin of
# macroxue/run (mx_d*) and traces/ (blk*, r*, whole*) that has none, or whose copy is older than the file (a trace that
# grew). Files changed in the last MINUTES (default 10) are skipped: a filler may still write them. Each copy is written
# only if it reads back as the raw words (repr_trace enc), and the md5 of the decoded stream equals the md5 of the raw
# file (repr_trace dec to a pipe). Originals are never touched. Data agent, 2026-11-21.
M=/mnt/steamlibrary/g2048math; B=/home/amipo/workspace/Glass-of-water/g2048/target_data/release/repr_trace; MIN=${1:-10}
for f in $M/macroxue/run/mx_d*.bin $M/traces/blk*.bin $M/traces/r[34]_*.bin $M/traces/whole*.bin; do
  [ -f "$f" ] || continue; z=${f%.bin}.rt2
  [ -n "$(find "$f" -mmin -$MIN)" ] && { echo "skip (changed in the last $MIN min): $(basename $f)"; continue; }
  [ -f "$z" ] && [ "$z" -nt "$f" ] && continue
  $B enc "$f" "$z" 19 | sed 's#.*/##' || { echo "FAILED enc $f"; continue; }
  a=$(md5sum < "$f" | cut -c1-32); b=$($B dec "$z" /dev/stdout 2>/dev/null | head -c $(stat -c %s "$f") | md5sum | cut -c1-32)
  [ "$a" = "$b" ] && echo "md5 equal $a $(basename $z)" || { echo "MD5 DIFFERS $(basename $z), removed"; rm -f "$z"; }
done

#!/bin/bash
# runs/speed_check_tdbands.sh REF NEW: tdlines before and after runs/speed_apply_tdbands.py (speed agent, 2026-11-18).
# One thread for the learning part (it is reproducible with one thread only), then --eval.
# 1. The same OUT bytes and the same --eval line (shares, mean score, moves) with five shapes and stages, with three
#    shapes, with lines and squares, at 1, 2 and 3 tiles ahead: the band reader gives the f32 of Net::v.
# 2. NEW --evalsums with G2048_BANDCHECK=1: every band-sum value agrees with the exact one to 2e-6 of the total size of
#    its terms (the rounding of f32; the run stops otherwise). Its games may differ from the exact ones.
# Each part runs in about 15 to 40 s on one thread.
REF=$1; NEW=$2; T=$(mktemp -d); bad=0; export RAYON_NUM_THREADS=1
line() { grep -a -o -- '--eval.*moves [0-9]*' $1; }
pair() { n=$1; shift; $REF $T/r.out "$@" > $T/r.log 2>&1; $NEW $T/n.out "$@" > $T/n.log 2>&1
  if cmp -s $T/r.out $T/n.out && [ -n "$(line $T/r.log)" ] && [ "$(line $T/r.log)" = "$(line $T/n.log)" ]; then echo "same   $n: OUT bytes and --eval line ($(line $T/n.log | grep -o 'mean score.*'))"; else echo "DIFF   $n"; bad=1; fi; }
case "${3:-all}" in all|a) pair "five shapes, 4 stages, 2 tiles ahead" 1500 5 --shapes lines,squares,L,T,S --stages 11,12,13 --eval 4 --ahead 2;; esac
case "${3:-all}" in all|b) pair "three shapes, 1 tile ahead" 1500 6 --shapes lines,squares,L --eval 12 --ahead 1
  pair "five shapes, 3 tiles ahead" 600 7 --shapes lines,squares,L,T,S --eval 1 --ahead 3
  pair "lines and squares, 2 tiles ahead" 1500 8 --squares --eval 4 --ahead 2;; esac
case "${3:-all}" in all|c) G2048_BANDCHECK=1 $NEW $T/s.out 1500 5 --shapes lines,squares,L,T,S --stages 11,12,13 --eval 4 --ahead 2 --evalsums > $T/s.log 2>&1
  if [ -n "$(line $T/s.log)" ] && ! grep -q panicked $T/s.log; then echo "same   --evalsums: every value within the rounding of f32 of the exact one ($(line $T/s.log | grep -o 'mean score.*'))"; else echo "DIFF   --evalsums: a value differs"; grep -a panicked -A2 $T/s.log | head -3; bad=1; fi;; esac
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"

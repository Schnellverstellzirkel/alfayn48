#!/bin/bash
# runs/speed_check_fastplay.sh RAILS PLAYBENCH TABLE LAYOUT BOARDS "STAGES" "SUMS" [N]: the library src/fastplay.rs against
# rails itself (speed agent, 2026-11-18). For the first N boards of BOARDS (u64 each, default 60) and three look-aheads
# (--ahead 6 --pcut 1e-2, --ahead 4 --pcut 1e-3, --ahead 3 exact): the value of every legal move as `rails --eval HEX`
# prints it (one decimal) and the chosen move must be those of TablePlayer::value_ahead and TablePlayer::best.
R=$1; PB=$2; TAB=$3; LAY=$4; BOARDS=$5; ST=$6; SU=$7; N=${8:-60}; T=$(mktemp -d); bad=0
for X in "6 1e-2" "4 1e-3" "3 0"; do set -- $X; K=$1; P=$2
  $PB $TAB $LAY $BOARDS --stages $ST --sums $SU --ahead $K --pcut $P --print $N > $T/lib 2> /dev/null
  : > $T/rails
  while read hex rest; do
    $R 1 1 --v 31 --ltab $TAB --lshapes lines,squares,L,T,S --lstages $ST --lsums $SU --llayout $LAY --ahead $K $([ "$P" != 0 ] && echo "--pcut $P") --eval $hex 2> /dev/null | python3 -c "
import sys, re
v = []; ch = 'none'
for l in sys.stdin:
    m = re.match(r'\s+(left|right|up|down)\s*: .* tiles ahead (-?[0-9.]+)', l)
    if m: v.append(m.group(1) + ' ' + m.group(2))
    m = re.search(r'chosen: Some\(\"(\w+)\"\)', l)
    if m: ch = m.group(1)
print('$hex ' + ' '.join(v) + ' | chosen ' + ch)" >> $T/rails
  done < $T/lib
  if cmp -s $T/lib $T/rails && [ -s $T/lib ]; then echo "same   --ahead $K --pcut $P: the values of every move and the chosen move on $N boards"; else echo "DIFF   --ahead $K --pcut $P"; diff $T/lib $T/rails | head -4 | cut -c1-200; bad=1; fi
done
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"

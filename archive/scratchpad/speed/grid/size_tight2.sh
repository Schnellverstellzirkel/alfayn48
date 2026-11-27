#!/bin/bash
# size_tight2.sh POOL STOPSUM OUT "NAME=OPTIONS" ..: leaves and CPU per move on the forty-stage table, 16 games from POOL to STOPSUM (appends to OUT)
cd /home/amipo/workspace/Glass-of-water/g2048; P=$1; ST=$2; O=$3; shift 3; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/szt.$$
B="$(sed 's/--stopat 15//' /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE40.txt) --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e40_f.bin --pool $P --stopsum $ST --ahead 6 --pcut 1e-2"
for arm in "$@"; do NAME=${arm%%=*}; OPT=${arm#*=}
  /usr/bin/time -f "%U" -o $T.t /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/rails_tight 16 9 $B $OPT > $T.out 2> $T.err
  echo "$NAME | $(cat $T.t) CPU s with the load | $(grep -o 'mean length [0-9]* moves' $T.out) | $(grep -o 'per move: .*leaves asked' $T.err) | $(md5sum < $T.out | cut -c1-8)" >> $O
done

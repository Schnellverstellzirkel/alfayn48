#!/bin/bash
# band.sh TAG ARRIVALS M SEED "STOP" RAILS "NAME=OPTIONS" ..: one band alone, every arm from the same arrival boards with the same seeds
# (M continuations per board, to the stop "--stopsum S" or "--stopat E"); the list of every arm is /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/TAG_NAME.list.
# The table: BE (file of rails options) and TAB (file of the table), default the twenty-two-stage table.
cd /home/amipo/workspace/Glass-of-water/g2048; TAG=$1; ARR=$2; M=$3; SD=$4; STOP=$5; R=$6; shift 6
B="$(sed 's/--stopat 15//' ${BE:-/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE22.txt}) --ltab ${TAB:-/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e22_r3_f.bin}"; n=$(( $(stat -c %s $ARR) / 8 ))
for arm in "$@"; do NAME=${arm%%=*}; OPT=${arm#*=}; O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/${TAG}_$NAME; [ -s $O.cpu ] && continue
  /usr/bin/time -f "%U" -o $O.cpu.tmp $R $(( n * M )) $SD $B $OPT --pool $ARR --poolrep $M $STOP --gamelist $O.list > $O.out 2> $O.err; mv $O.cpu.tmp $O.cpu
  echo "$TAG $NAME ($OPT) | $(cat $O.cpu) CPU s | $(awk '{n++; a += $1} END {printf "%d of %d arrive (%.1f%%)", a, n, 100 * a / n}' $O.list)" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/$TAG.log
done

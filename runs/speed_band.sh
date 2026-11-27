#!/bin/bash
# runs/speed_band.sh RAILS OUTDIR ARRIVALS M SEED "STOP" "COMMON ARGS" "NAME=OPTIONS" ..: one stretch of the game alone, every arm from the
# same boards with the same seeds (speed agent, 2026-11-19; the tool of the look-ahead grid, SPEED.md).
# ARRIVALS: boards (u64 each), for example the stageK.arr of runs/speed_split_rails.sh or the file of rails --arrivals. Every arm plays M games
# from every board (rails --pool ARRIVALS --poolrep M) to STOP ("--stopsum S" or "--stopat E"). COMMON ARGS: the table and its options, without
# a stop. An arm is NAME=its own options (for example "plain=--ahead 6 --pcut 1e-2"). Games of the same index start from the same board with
# the same seed in every arm, so runs/speed_bandpair.py pairs the arms board by board: an error of about 1 point for a tenth of the cost of
# a whole reading. Writes OUTDIR/NAME.list (rails --gamelist), NAME.arr (the boards that arrived, for the next stretch), NAME.cpu, and a
# line per arm in OUTDIR/log. An arm whose NAME.cpu exists is not run again.
R=$1; D=$2; ARR=$3; M=$4; SD=$5; STOP=$6; COMMON=$7; shift 7; mkdir -p $D; n=$(( $(stat -c %s $ARR) / 8 )); lists=""
for arm in "$@"; do NAME=${arm%%=*}; OPT=${arm#*=}; lists="$lists $D/$NAME.list"; [ -s $D/$NAME.cpu ] && continue
  /usr/bin/time -f "%U" -o $D/$NAME.cpu.tmp $R $(( n * M )) $SD $COMMON $OPT --pool $ARR --poolrep $M $STOP --gamelist $D/$NAME.list --arrivals $D/$NAME.arr > $D/$NAME.out 2> $D/$NAME.err; mv $D/$NAME.cpu.tmp $D/$NAME.cpu
  echo "$NAME ($OPT) | $(cat $D/$NAME.cpu) CPU s | $(awk '{n++; a += $1} END {printf "%d of %d arrive (%.2f%%)", a, n, 100 * a / n}' $D/$NAME.list) | $(grep -h '^sched' $D/$NAME.err | cut -c1-150)" >> $D/log
done
python3 $(dirname $0)/speed_bandpair.py $M $lists | tee -a $D/log

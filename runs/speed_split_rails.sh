#!/bin/bash
# runs/speed_split_rails.sh RAILS OUTDIR N SEED "STOPS" POOL "RAILS ARGS": a reading of a rare tile in several stages
# (speed agent, 2026-11-18; rails needs runs/speed_apply_rluck.py).
# N games start from the boards of POOL (use "RAILS ARGS" for --poolmin, --poolmax; POOL = none: from empty boards).
# STOPS: the stops in order, each "s24576:3" (a tile sum of 24576 or more, 3 continuations from every arrival of the stop
# before) or "e15:3" (a tile of 2^15); the count of the first stop is not used. The last stop is the tile that is judged.
# Example for the 32768 from boards with a 16384: "s24576:1 s28672:3 s30720:3 s31744:3 e15:3".
# Every stage stops at its stop, writes the boards that arrived and its list; the next stage plays its continuations
# from these boards with other seeds. At the end runs/speed_rluckfit.py --chain gives the share with its error, and the
# plain games that would give the same error. The CPU time of every stage is in OUTDIR/stageK.cpu.
R=$1; O=$2; N=$3; SEED=$4; STOPS=($5); POOL=$6; ARGS=$7; mkdir -p $O; chain=""; k=0; pool=$POOL; total=0; here=$(dirname $0)
for st in "${STOPS[@]}"; do k=$((k + 1)); what=${st%%:*}; m=${st##*:}
  case $what in s*) stop="--stopsum ${what#s}";; e*) stop="--stopat ${what#e}";; *) echo "a stop is sSUM:M or eEXP:M"; exit 1;; esac
  if [ $k = 1 ]; then games=$N; from=$([ "$pool" = none ] && echo "" || echo "--pool $pool"); else n=$(( $(stat -c %s $O/stage$((k - 1)).arr) / 8 )); games=$((n * m)); from="--pool $O/stage$((k - 1)).arr --poolrep $m"; fi
  if [ "$games" = 0 ]; then echo "no game arrived at stop $((k - 1)): the share is 0 of $N"; exit 0; fi
  # the options of the pool in ARGS (--poolmin, --poolmax) are for the first stage only
  a=$ARGS; if [ $k -gt 1 ]; then a=$(echo "$ARGS" | sed -E 's/--pool(min|max) [0-9]+//g'); fi
  /usr/bin/time -f "%U" -o $O/stage$k.cpu $R $games $((SEED + k)) $a $from $stop --arrivals $O/stage$k.arr --gamelist $O/stage$k.list > $O/stage$k.out 2> $O/stage$k.err
  total=$(echo "$total $(cat $O/stage$k.cpu)" | awk '{print $1 + $2}')
  echo "stage $k ($what): $games games, $(( $(stat -c %s $O/stage$k.arr) / 8 )) arrived, $(cat $O/stage$k.cpu) CPU s"
  chain="$chain $([ $k -gt 1 ] && echo $m) $O/stage$k.list"
done
echo "$total" > $O/total.cpu
python3 $here/speed_rluckfit.py --chain $chain --cpu $total ${PLAINCOST:+--plaincost $PLAINCOST}

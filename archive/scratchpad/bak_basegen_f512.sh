#!/bin/bash
# runs/sched/basegen.sh [CHUNK] (scheduling agent, 2026-11-24 01:08): the card base-generation filler. It plays the bases of
# runs/sched/basegen.list for the live key (runs/sched/bases.py make ... --chunk CHUNK) one after the other and exits when
# all are in the catalog. GAMES 0 = the size of the pool. Submit as a card filler that yields, at the lowest value:
#   runs/qrun.sh speed 1 8 --gpu 600 --gshared f94:5800 --shared f94:6 --filler --yield --value 20 -- bash runs/sched/basegen.sh 256
# The planner stops it (and requeues it) when a normal card job wants the card; a stop loses one chunk at most.
# First run: a byte check that two chunks with --first equal one run (out and trace), on 10 games from empty, seed 9901.
cd /home/amipo/workspace/Glass-of-water/g2048; CH=${1:-256}; export PLAYER_BIN=${PLAYER_BIN:-/mnt/steamlibrary/g2048math/bin/luck_trim}; unset PLAYER_DROP
OK=/mnt/steamlibrary/g2048math/traces/base/.chunk_ok
if ! [ -f $OK ]; then T=$(mktemp -d -p /mnt/steamlibrary/g2048math/traces/base chk.XXXX)
  read -r BO BT < <(python3 runs/sched/bases.py make - 9901 10) || { echo "basegen: no 10-game reference base"; exit 3; }
  for c in 0 1; do bash runs/player.sh 5 9901 $T/$c.out "" --first $((5 * c)) --trace $T/$c.tr --tracex > /dev/null 2>&1; done
  cat $T/0.out $T/1.out | cmp -s - $BO && cat $T/0.tr $T/1.tr | cmp -s - $BT || { echo "basegen: CHUNK CHECK FAILED ($T)"; exit 4; }
  echo "basegen: chunk check passed $(date +%H:%M) (two chunks of 5 = one run of 10: out and trace)"; date > $OK; rm -r $T; fi
grep -v '^#' runs/sched/basegen.list | while read -r P S G; do [ -n "$P" ] || continue
  [ "$G" = 0 ] && G=$(( $(stat -c %s $P) / 8 ))
  python3 runs/sched/bases.py find "$P" $S $G > /dev/null && continue
  t0=$(date +%s); python3 runs/sched/bases.py make "$P" $S $G --chunk $CH || exit 3
  echo "basegen: $(basename $P .bin) seed $S, $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M))"
done
echo "basegen: every base of the list is in the catalog ($(date +%H:%M))"

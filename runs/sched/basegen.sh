#!/bin/bash
# runs/sched/basegen.sh [CHUNK] (scheduling agent, 2026-11-24 01:08): the card base-generation filler. It plays the bases of
# runs/sched/basegen.list for the live key (runs/sched/bases.py make ... --chunk CHUNK) one after the other and exits when
# all are in the catalog. GAMES 0 = the size of the pool. Submit as a card filler that yields, at the lowest value:
#   runs/qrun.sh speed 1 8 --gpu 600 --gshared f94:5800 --shared f94:6 --filler --yield --value 20 -- bash runs/sched/basegen.sh 256
# The planner stops it (and requeues it) when a normal card job wants the card; a stop loses one chunk at most.
# First run: a byte check that two chunks with --first equal one run (out and trace), on 10 games from empty, seed 9901.
cd /home/amipo/workspace/Glass-of-water/g2048; CH=${1:-256}; export PLAYER_BIN=${PLAYER_BIN:-/mnt/steamlibrary/g2048math/bin/luck_v26}; unset PLAYER_DROP
# 2026-11-24 09:25 (the coordinator: the filler as the fourth card client at FLIGHT 512, about 4.0 GB in place of 5.0): with
# PLAYER_CONF=runs/sched/player_fN.conf (set at submit, so the planner reads the flight in its shape) the copy is rebuilt here
# from runs/player.conf with FLIGHT=N. FLIGHT never changes a move (ct6a), and the base key strips the FLIGHT= line; the key
# of the copy must equal the key of the live conf, else no base is made.
# 18:45: runs/sched/player_fNlL.conf also sets G2048_LEV=L (L0: the v24 path of luck_v25, lighter on RAM and card beside the union)
if [[ "${PLAYER_CONF:-}" =~ ^runs/sched/player_f([0-9]+)(l([0-9]+))?\.conf$ ]]; then
  sed "s/^FLIGHT=.*/FLIGHT=${BASH_REMATCH[1]}/" runs/player.conf > $PLAYER_CONF.new && mv $PLAYER_CONF.new $PLAYER_CONF
  [ -n "${BASH_REMATCH[3]}" ] && { sed -i "s/^export G2048_LEV=.*/export G2048_LEV=${BASH_REMATCH[3]}/" $PLAYER_CONF; grep -q "^export G2048_LEV=${BASH_REMATCH[3]}$" $PLAYER_CONF || { echo "basegen: no G2048_LEV line to set"; exit 5; }; }
  k1=$(python3 runs/sched/bases.py key 2>/dev/null | cut -d" " -f1); k0=$(PLAYER_CONF=runs/player.conf python3 runs/sched/bases.py key 2>/dev/null | cut -d" " -f1)
  [ -n "$k1" ] && [ "$k1" = "$k0" ] || { echo "basegen: the key of $PLAYER_CONF ($k1) is not the live key ($k0)"; exit 5; }
  echo "basegen: $PLAYER_CONF at FLIGHT ${BASH_REMATCH[1]}, key $k1"; fi
OK=/mnt/steamlibrary/g2048math/traces/base/.chunk_ok
if ! [ -f $OK ]; then T=$(mktemp -d -p /mnt/steamlibrary/g2048math/traces/base chk.XXXX)
  read -r BO BT < <(python3 runs/sched/bases.py make - 9901 10) || { echo "basegen: no 10-game reference base"; exit 3; }
  for c in 0 1; do bash runs/player.sh 5 9901 $T/$c.out "" --first $((5 * c)) --trace $T/$c.tr --tracex > /dev/null 2>&1; done
  cat $T/0.out $T/1.out | cmp -s - $BO && cat $T/0.tr $T/1.tr | cmp -s - $BT || { echo "basegen: CHUNK CHECK FAILED ($T)"; exit 4; }
  echo "basegen: chunk check passed $(date +%H:%M) (two chunks of 5 = one run of 10: out and trace)"; date > $OK; rm -r $T; fi
# 19:45: the list is read by process substitution, not a pipe: an exit inside a piped loop left only the subshell, and at 19:41
# a failed chunk (exit 3) ended the filler with exit 0 and "every base of the list is in the catalog". A failed make is tried
# once more (19:41:45: one chunk panicked in fastgpu.rs on a RecvError; the next run resumes at the failed chunk).
while read -r P S G; do [ -n "$P" ] || continue
  [ "$G" = 0 ] && G=$(( $(stat -c %s $P) / 8 ))
  python3 runs/sched/bases.py find "$P" $S $G > /dev/null && continue
  python3 runs/sched/bases.py busy "$P" $S $G && { echo "basegen: $(basename $P .bin) seed $S is being made by another filler; next"; continue; }   # 10:25: two fillers
  t0=$(date +%s); python3 runs/sched/bases.py make "$P" $S $G --chunk $CH || { echo "basegen: one retry ($(date +%H:%M))"; python3 runs/sched/bases.py make "$P" $S $G --chunk $CH; } || exit 3
  echo "basegen: $(basename $P .bin) seed $S, $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M))"
done < <(grep -v '^#' runs/sched/basegen.list | { [ -n "${BASEGEN_REVERSE:-}" ] && tac || cat; })
echo "basegen: every base of the list is in the catalog ($(date +%H:%M))"

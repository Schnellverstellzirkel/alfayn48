#!/bin/bash
# techA/surv/surv3.sh SEED GAMES (techniques agent A, 2026-11-24): the survival override arm (Lean 9.84, 9.85, 9.87) on luck_t3, read by
# runs/seqarm.py with --follow LO 23552 against the catalog base own23552 SEED (our own games split at 23552; st13c starts there, st12i at
# 26880). Arm: on boards with tile sum 23552 to 31743, at most 1 empty cell, where a masked table forced the move, play the move of best
# exact survival over 10 tiles when it beats the table move by 2 points or more. The 10 tiles are computed only where a 6-tile screen shows
# a gap of 1 point or more (--survscreen 6:0.01, coordinator 02:20): at 10 tiles everywhere the arm cost 264 s a game against 7.7.
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; G=$2; O=/mnt/steamlibrary/g2048math/techA/surv/v$1; mkdir -p $O; unset PLAYER_DROP
P=/mnt/steamlibrary/g2048math/pools/own/own23552.bin
read -r BO BT < <(python3 runs/sched/bases.py find $P $S $G) || { echo "no base"; exit 3; }
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_t3s; F="--follow $BT:$BO:23552"
A="--survive 10 --survscreen 6:0.01 --seps 0.02 --survall --survemp 1 --survforced --survbest --survmin 23552 --survmax 31744"
if ! [ -e $O/off.ok ]; then bash runs/player.sh 64 $S $O/off.out $P --first 1464 $F > /dev/null 2>&1
  cmp -s $O/off.out <(sed -n 1465,1528p $BO) && touch $O/off.ok || { echo "CHECK 1 FAILED: flags off with --first do not give the base rows"; exit 3; }; echo "check 1 passed $(date +%H:%M)"; fi
if ! [ -e $O/chk.ok ]; then bash runs/player.sh 16 $S $O/chk.out $P $A > /dev/null 2>&1; bash runs/player.sh 16 $S $O/chkf.out $P $A $F > /dev/null 2>&1
  [ -s $O/chk.out ] && cmp -s $O/chk.out $O/chkf.out && touch $O/chk.ok || { echo "CHECK 2 FAILED (full against follow)"; exit 3; }
  echo "check 2 passed $(date +%H:%M): $(grep -o '[0-9.]* s per game per core' $O/chkf.log) (follow), $(grep -o 'asked on.*' $O/chkf.log) | $(grep -o 'survscreen.*' $O/chkf.log)"; fi
echo "surv10s: $(python3 runs/seqarm.py --base $BO --games $G --seed $S --pool $P --out $O/surv10s -- $A $F | tail -1)"
for k in 0 1 2 3; do [ -f $O/surv10s.$k.log ] && echo "  chunk $k: $(grep -o 'asked on.*' $O/surv10s.$k.log) | $(grep -o 'survscreen.*' $O/surv10s.$k.log)"; done

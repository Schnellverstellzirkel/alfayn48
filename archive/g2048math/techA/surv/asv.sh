#!/bin/bash
# techA/surv/asv.sh SEED GAMES (techniques agent A, 2026-11-24, STRATEGY round 3b idea 1, aftershocks): for 40 moves after a tight-visit start
# (full board, a legal move, at most one merge), boards with tile sum 16384 to 31743 are searched one ply deeper. Read by runs/seqarm.py with
# --follow 16384 against the catalog base own16384 SEED (our own games split at 16384). Binary luck_t3a (luck_t3s plus --aftershock).
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; G=$2; O=/mnt/steamlibrary/g2048math/techA/surv/a$1; mkdir -p $O; unset PLAYER_DROP
P=/mnt/steamlibrary/g2048math/pools/own/own16384.bin
read -r BO BT < <(python3 runs/sched/bases.py find $P $S $G) || { echo "no base"; exit 3; }
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_t3a; F="--follow $BT:$BO:16384"; A="--aftershock 16384:31744:40:1"
if ! [ -e $O/off.ok ]; then bash runs/player.sh 64 $S $O/off.out $P --first 1482 $F > /dev/null 2>&1
  cmp -s $O/off.out <(sed -n 1483,1546p $BO) && touch $O/off.ok || { echo "CHECK 1 FAILED: flags off with --first do not give the base rows"; exit 3; }; echo "check 1 passed $(date +%H:%M)"; fi
if ! [ -e $O/chk.ok ]; then bash runs/player.sh 16 $S $O/chk.out $P $A > /dev/null 2>&1; bash runs/player.sh 16 $S $O/chkf.out $P $A $F > /dev/null 2>&1
  [ -s $O/chk.out ] && cmp -s $O/chk.out $O/chkf.out && touch $O/chk.ok || { echo "CHECK 2 FAILED (full against follow)"; exit 3; }
  echo "check 2 passed $(date +%H:%M): $(grep -o '[0-9.]* s per game per core' $O/chkf.log) (follow), $(grep -o 'aftershock.*' $O/chkf.log)"; fi
echo "as40: $(python3 runs/seqarm.py --base $BO --games $G --seed $S --pool $P --out $O/as40 -- $A $F | tail -1)"
for k in 0 1 2 3; do [ -f $O/as40.$k.log ] && echo "  chunk $k: $(grep -o 'aftershock.*' $O/as40.$k.log) | $(grep -o '[0-9.]* s per game per core' $O/as40.$k.log)"; done

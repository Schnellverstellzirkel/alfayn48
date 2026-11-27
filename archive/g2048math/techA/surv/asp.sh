#!/bin/bash
# techA/surv/asv.sh SEED GAMES (techniques agent A, 2026-11-24, STRATEGY round 3b idea 1, aftershocks): for 40 moves after a tight-visit start
# (full board, a legal move, at most one merge), boards with tile sum 16384 to 31743 are searched at the usual depth with cprob 0
# (every spawn branch to full depth) instead of 0.05. Same window as as40, other response. Read by runs/seqarm.py with
# --follow 16384 against the catalog base own16384 SEED (our own games split at 16384). Binary luck_t3p (luck_t3a plus the cprob field).
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; G=$2; O=/mnt/steamlibrary/g2048math/techA/surv/p$1; mkdir -p $O; unset PLAYER_DROP
P=/mnt/steamlibrary/g2048math/pools/own/own16384.bin
read -r BO BT < <(python3 runs/sched/bases.py find $P $S $G) || { echo "no base"; exit 3; }
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_t3p PLAYER_CONF=/mnt/steamlibrary/g2048math/techA/surv/flight.conf ASP_FLIGHT=128;   # 128 games in flight: 3.0 GB resident (aspmem.sh, same bytes)
 F="--follow $BT:$BO:16384"; A="--aftershock 16384:31744:40:0:0"
if ! [ -e $O/old.ok ]; then bash runs/player.sh 16 2 $O/old.out $P --aftershock 16384:31744:40:1 --follow $BT:$BO:16384 > /dev/null 2>&1
  [ $S = 2 ] && cmp -s $O/old.out /mnt/steamlibrary/g2048math/techA/surv/a2/chkf.out && touch $O/old.ok || { echo "CHECK 0 FAILED: the old four-field arm does not give luck_t3a's rows"; exit 3; }; echo "check 0 passed $(date +%H:%M)"; fi
if ! [ -e $O/off.ok ]; then bash runs/player.sh 64 $S $O/off.out $P --first 1482 $F > /dev/null 2>&1
  cmp -s $O/off.out <(sed -n 1483,1546p $BO) && touch $O/off.ok || { echo "CHECK 1 FAILED: flags off with --first do not give the base rows"; exit 3; }; echo "check 1 passed $(date +%H:%M)"; fi
if ! [ -e $O/chk.ok ]; then bash runs/player.sh 16 $S $O/chk.out $P $A > /dev/null 2>&1; bash runs/player.sh 16 $S $O/chkf.out $P $A $F > /dev/null 2>&1
  [ -s $O/chk.out ] && cmp -s $O/chk.out $O/chkf.out && touch $O/chk.ok || { echo "CHECK 2 FAILED (full against follow)"; exit 3; }
  echo "check 2 passed $(date +%H:%M): $(grep -o '[0-9.]* s per game per core' $O/chkf.log) (follow), $(grep -o 'aftershock.*' $O/chkf.log; grep -o '[0-9.]* s per game per core' /mnt/steamlibrary/g2048math/techA/surv/a2/chkf.log | sed 's/^/as40 cost /')"
  c=$(grep -o '[0-9.]* s per game per core' $O/chkf.log | cut -d' ' -f1); python3 -c "import sys; sys.exit(0 if float('${c:-999}') < 30 else 1)" || { echo "COST STOP: $c s per game per core"; exit 3; }; fi
echo "asp0: $(python3 runs/seqarm.py --base $BO --games $G --seed $S --pool $P --out $O/asp0 -- $A $F | tail -1)"
for k in 0 1 2 3; do [ -f $O/asp0.$k.log ] && echo "  chunk $k: $(grep -o 'aftershock.*' $O/asp0.$k.log) | $(grep -o '[0-9.]* s per game per core' $O/asp0.$k.log)"; done

#!/bin/bash
# techA/surv/arms.sh SEED GAMES (techniques agent A, 2026-11-24): the round 3 arms on luck_t3 (the shared luck.rs c0c4db513db2 with
# --first, plus --survforced/--survbest/--survmin/--survmax, --deadsq and --free1024, all off by default), read by runs/seqarm.py
# (4 looks, O'Brien-Fleming) with --follow LO 31744 against the catalog base split28672 SEED (our own games split at 28672).
#   dsq0  --deadsq 31744:32256      a move whose afterstate holds a pocket (a tile of 64 or less walled by 1024+ tiles or the wall) -> best clean move
#   dsq1  --deadsq 31744:32256:1    also walled empty cells
#   f1k0  --free1024 31744:32768:0  a lone 1024 move (no tile of 2048+ moves) that the mask forbids is offered to the search
#   f1kr  --free1024 31744:32768:0:1  the same, only moves that keep the 1024 in its row (Lean 9.93: the value is along row 1)
# Check 1: --deadsq 0:0 (no move changes, pocket counts) over all GAMES must equal the base bytes. Check 2: each arm in full equals its
# follow run on 16 games. Check 3: the first chunk's --first: 16 games from game 1438 of the off run equal base rows 1439..1454.
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; G=$2; O=/mnt/steamlibrary/g2048math/techA/surv/s$1; mkdir -p $O; unset PLAYER_DROP
P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
read -r BO BT < <(python3 runs/sched/bases.py find $P $S $G) || { echo "no base"; exit 3; }
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_t3; F="--follow $BT:$BO:31744"
if ! [ -e $O/first.ok ]; then bash runs/player.sh 16 $S $O/first.chk.out $P --first 1438 --deadsq 0:0 $F > /dev/null 2>&1
  cmp -s $O/first.chk.out <(sed -n 1439,1454p $BO) && touch $O/first.ok || { echo "CHECK 3 FAILED: --first with --follow"; exit 3; }; echo "check 3 passed $(date +%H:%M)"; fi
if ! [ -e $O/off.ok ]; then bash runs/player.sh $G $S $O/off.out $P --deadsq 0:0 $F > /dev/null 2>&1
  cmp -s $O/off.out <(head -$G $BO) && touch $O/off.ok || { echo "CHECK 1 FAILED: flags off do not give the base bytes"; exit 3; }
  echo "check 1 passed $(date +%H:%M): base: $(grep -o 'boards in 31744.*' $O/off.log) | $(grep -o 'stub slides.*' $O/off.log)"; fi
for arm in "dsq0 --deadsq 31744:32256" "dsq1 --deadsq 31744:32256:1" "f1k0 --free1024 31744:32768:0 --deadsq 0:0" "f1kr --free1024 31744:32768:0:1 --deadsq 0:0"; do
  set -- $arm; n=$1; shift; A="$*"; [ -e $O/$n.done ] && continue
  if ! [ -e $O/$n.chk.ok ]; then bash runs/player.sh 16 $S $O/$n.chk.out $P $A > /dev/null 2>&1
    bash runs/player.sh 16 $S $O/$n.chkf.out $P $A $F > /dev/null 2>&1
    [ -s $O/$n.chk.out ] && cmp -s $O/$n.chk.out $O/$n.chkf.out && touch $O/$n.chk.ok || { echo "$n: CHECK 2 FAILED (full against follow)"; continue; }; fi
  echo "$n: $(python3 runs/seqarm.py --base $BO --games $G --seed $S --pool $P --out $O/$n -- $A $F | tail -1)"; touch $O/$n.done
  for k in 0 1 2 3; do [ -f $O/$n.$k.log ] && echo "  chunk $k: $(grep -o 'boards in 31744.*' $O/$n.$k.log) | $(grep -oE 'free1024: .*|deadsq: asked.*no clean move on [0-9.]+' $O/$n.$k.log | head -1) | $(grep -o 'stub slides.*' $O/$n.$k.log)"; done
done

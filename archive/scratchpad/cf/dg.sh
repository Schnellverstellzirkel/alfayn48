#!/bin/bash
# cf/dg.sh SEED (networks agent 2026-11-23, coordinator's arm (b), Lean 9.85): live player plus a danger term at the leaves from 30720:
# every board to move with tile sum 30720 or more is searched by a second CPU searcher (--cfull 30720:16:0.05, the live cprob) whose
# leaves with at most 2 empty cells are worth v (1 - L D2) (--cdanger L, Search::danger). L = 1 and 0.5, as --follow arms from 30720 on
# scheduling's split28672 bases. Checks first (16 games): (1) luck_dg with no option gives the base rows; (2) the CPU searcher with L = 0
# gives the base rows too (so only the danger term differs); (3) each arm in full equals its follow run. Arms log --srclog.
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
D=/mnt/steamlibrary/g2048math/traces/reread/split28672_$S; O=/mnt/steamlibrary/g2048math/traces/reread/dg_$S; mkdir -p $O
export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_dg; unset PLAYER_DROP; G=$(( $(stat -c %s $P) / 8 )); F="--follow $D/base.tr:$D/base.out:30720"
for c in off:"" l0:"--cfull 30720:16:0.05 --cdanger 0"; do n=${c%%:*}; a=${c#*:}; [ -e $O/$n.ok ] && continue; t0=$(date +%s)
  bash runs/player.sh 16 $S $O/$n.chk.out $P $a $F > /dev/null 2>&1
  cmp -s $O/$n.chk.out <(head -16 $D/base.out) && { touch $O/$n.ok; echo "seed $S check $n passed in $(( $(date +%s) - t0 )) s"; } || { echo "seed $S: CHECK FAILED ($n does not give the base rows)"; exit 3; }; done
for arm in dg1:1 dg05:0.5; do n=${arm%%:*}; l=${arm#*:}; [ -s $O/$n.out ] && continue; A="--cfull 30720:16:0.05 --cdanger $l"
  bash runs/player.sh 16 $S $O/$n.chk.out $P $A > /dev/null 2>&1
  bash runs/player.sh 16 $S $O/$n.chkf.out $P $A $F > /dev/null 2>&1
  cmp -s $O/$n.chk.out $O/$n.chkf.out || { echo "seed $S $n: CHECK FAILED (full against follow)"; continue; }
  t0=$(date +%s)
  bash runs/player.sh $G $S $O/$n.part.out $P $A $F --trace $O/$n.tr --tracex --srclog $O/$n.src > /dev/null 2>&1 && [ $(wc -l < $O/$n.part.out) -eq $G ] \
    && { mv $O/$n.part.out $O/$n.out; mv $O/$n.part.log $O/$n.log; echo "seed $S $n: $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M)), checks passed"; } || echo "seed $S $n: failed ($O/$n.part.log)"
done

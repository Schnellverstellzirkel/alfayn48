#!/bin/bash
# cf/arm.sh SEED (networks agent 2026-11-23, coordinator's arm (a)): live player plus --cfull 30720:1:P (cprob P on boards with at most
# one empty cell from tile sum 30720), P = 0 and 0.005, as --follow arms on scheduling's split28672 bases (luck_fol, live conf), LO 30720.
# Checks first (16 games): (1) luck_cf with --cfull off, follow, gives the base's first 16 rows (luck_cf plays as luck_fol);
# (2) each arm played in full gives the same 16 rows as its follow run. Arms are traced with --srclog for the first-difference count.
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin; [ -f $P ] || P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sp/split28672.bin
D=/mnt/steamlibrary/g2048math/traces/reread/split28672_$S; O=/mnt/steamlibrary/g2048math/traces/reread/cf_$S; mkdir -p $O
export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_cf; unset PLAYER_DROP; G=$(( $(stat -c %s $P) / 8 )); F="--follow $D/base.tr:$D/base.out:30720"
if ! [ -e $O/off.ok ]; then bash runs/player.sh 16 $S $O/off.chk.out $P $F > /dev/null 2>&1
  cmp -s $O/off.chk.out <(head -16 $D/base.out) && touch $O/off.ok || { echo "seed $S: CHECK FAILED, luck_cf with --cfull off does not give the base rows"; exit 3; }; fi
for arm in cf0:0 cf005:0.005; do n=${arm%%:*}; p=${arm#*:}; [ -s $O/$n.out ] && continue
  bash runs/player.sh 16 $S $O/$n.chk.out $P --cfull 30720:1:$p > /dev/null 2>&1
  bash runs/player.sh 16 $S $O/$n.chkf.out $P --cfull 30720:1:$p $F > /dev/null 2>&1
  cmp -s $O/$n.chk.out $O/$n.chkf.out || { echo "seed $S $n: CHECK FAILED (full against follow)"; continue; }
  t0=$(date +%s)
  bash runs/player.sh $G $S $O/$n.part.out $P --cfull 30720:1:$p $F --trace $O/$n.tr --tracex --srclog $O/$n.src > /dev/null 2>&1 && [ $(wc -l < $O/$n.part.out) -eq $G ] \
    && { mv $O/$n.part.out $O/$n.out; mv $O/$n.part.log $O/$n.log; echo "seed $S $n: $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M)), checks passed"; } || echo "seed $S $n: failed ($O/$n.part.log)"
done

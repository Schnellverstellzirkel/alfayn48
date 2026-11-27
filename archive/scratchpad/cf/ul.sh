#!/bin/bash
# cf/ul.sh ARMS... (networks agent 2026-11-24, coordinator's order): the looser one-move mask (--umloose LO:HI:E:M, luck_sh) on the
# split28672 seed 1 pool, CPU path, paired with base split28672_1 (same seeds). ARM = NAME:LO:HI:E:M. The pool starts at 28672, so an arm
# from 28672 plays in full (no --follow). Check first (16 games): luck_sh with --umloose on an empty band gives the base rows.
cd /home/amipo/workspace/Glass-of-water/g2048
S=1; P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
D=/mnt/steamlibrary/g2048math/traces/reread/split28672_$S; O=/mnt/steamlibrary/g2048math/traces/reread/ul_$S; mkdir -p $O
export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_sh PLAYER_FLIGHT=0; unset PLAYER_DROP; G=$(( $(stat -c %s $P) / 8 ))
if ! [ -e $O/off.ok ]; then bash runs/player.sh 16 $S $O/off.chk.out $P --umloose 28672:28672:2:0 > /dev/null 2>&1
  cmp -s $O/off.chk.out <(head -16 $D/base.out) && { touch $O/off.ok; echo "check off passed ($(date +%H:%M))"; } || { echo "CHECK FAILED: luck_sh with --umloose off does not give the base rows"; exit 3; }; fi
for arm in "$@"; do n=${arm%%:*}; A="--umloose ${arm#*:}"; [ -s $O/$n.out ] && continue; t0=$(date +%s)
  bash runs/player.sh $G $S $O/$n.part.out $P $A --trace $O/$n.tr --tracex --srclog $O/$n.src > /dev/null 2>&1 && [ $(wc -l < $O/$n.part.out) -eq $G ] \
    && { mv $O/$n.part.out $O/$n.out; mv $O/$n.part.log $O/$n.log; echo "$n: $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M)), check passed"; } || echo "$n: failed ($O/$n.part.log)"
done

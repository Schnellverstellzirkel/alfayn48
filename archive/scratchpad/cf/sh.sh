#!/bin/bash
# cf/sh.sh ARMS... (networks agent 2026-11-24, round 3 idea 1): the survival shield (--shield 30720:K:EPS, luck_sh) as follow arms from
# 30720 on base split28672 seed 1, CPU path. ARM = NAME:K:EPS. Checks first (16 games): (1) luck_sh on the CPU path with the shield
# unable to fire (EPS 2) gives the base rows; (2) each arm in full equals its follow run. Arms log --srclog (code 8 = shield).
cd /home/amipo/workspace/Glass-of-water/g2048
S=1; P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
D=/mnt/steamlibrary/g2048math/traces/reread/split28672_$S; O=/mnt/steamlibrary/g2048math/traces/reread/sh_$S; mkdir -p $O
export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_sh PLAYER_FLIGHT=0; unset PLAYER_DROP; G=$(( $(stat -c %s $P) / 8 )); F="--follow $D/base.tr:$D/base.out:30720"
if ! [ -e $O/off.ok ]; then bash runs/player.sh 16 $S $O/off.chk.out $P --shield 30720:4:2 $F > /dev/null 2>&1
  cmp -s $O/off.chk.out <(head -16 $D/base.out) && { touch $O/off.ok; echo "check off passed"; } || { echo "CHECK FAILED: luck_sh with the shield off does not give the base rows"; exit 3; }; fi
for arm in "$@"; do n=${arm%%:*}; ke=${arm#*:}; [ -s $O/$n.out ] && continue; A="--shield 30720:$ke"
  bash runs/player.sh 16 $S $O/$n.chk.out $P $A > /dev/null 2>&1
  bash runs/player.sh 16 $S $O/$n.chkf.out $P $A $F > /dev/null 2>&1
  cmp -s $O/$n.chk.out $O/$n.chkf.out || { echo "$n: CHECK FAILED (full against follow)"; continue; }
  t0=$(date +%s)
  bash runs/player.sh $G $S $O/$n.part.out $P $A $F --trace $O/$n.tr --tracex --srclog $O/$n.src > /dev/null 2>&1 && [ $(wc -l < $O/$n.part.out) -eq $G ] \
    && { mv $O/$n.part.out $O/$n.out; mv $O/$n.part.log $O/$n.log; echo "$n: $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M)), checks passed"; } || echo "$n: failed ($O/$n.part.log)"
done

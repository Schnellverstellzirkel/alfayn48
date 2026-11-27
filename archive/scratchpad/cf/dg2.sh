#!/bin/bash
# cf/dg2.sh (networks agent 2026-11-23 20:45): arm (b) on the CPU path. The flight run of cf/dg.sh died in fastgpu::par_games ("a game did
# not finish") when every board from 30720 went to the CPU searcher; the same settings run fine without the flight (PLAYER_FLIGHT=0, --fold).
# So the arms play on the CPU path, on top of the flight base of split28672 seed 1, with --cdgate 2 (only roots that can reach a leaf with
# at most 2 empty cells go to the danger searcher). Checks first (16 games): (1) the CPU path with no option gives the base rows;
# (2) the danger searcher with L = 0 gives the base rows; (3) each arm in full equals its follow run. Arms log --srclog.
cd /home/amipo/workspace/Glass-of-water/g2048
S=1; P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
D=/mnt/steamlibrary/g2048math/traces/reread/split28672_$S; O=/mnt/steamlibrary/g2048math/traces/reread/dg_$S; mkdir -p $O
export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_dg2 PLAYER_FLIGHT=0; unset PLAYER_DROP; G=$(( $(stat -c %s $P) / 8 )); F="--follow $D/base.tr:$D/base.out:30720"
for c in cpuoff:"" cpul0:"--cfull 30720:16:0.05 --cdanger 0 --cdgate 2"; do n=${c%%:*}; a=${c#*:}; [ -e $O/$n.ok ] && continue; t0=$(date +%s)
  bash runs/player.sh 16 $S $O/$n.chk.out $P $a $F > /dev/null 2>&1
  cmp -s $O/$n.chk.out <(head -16 $D/base.out) && { touch $O/$n.ok; echo "check $n passed in $(( $(date +%s) - t0 )) s"; } || { echo "CHECK FAILED: $n does not give the base rows"; exit 3; }; done
for arm in dg1:1 dg05:0.5; do n=${arm%%:*}; l=${arm#*:}; [ -s $O/$n.out ] && continue; A="--cfull 30720:16:0.05 --cdanger $l --cdgate 2"
  bash runs/player.sh 16 $S $O/$n.chk.out $P $A > /dev/null 2>&1
  bash runs/player.sh 16 $S $O/$n.chkf.out $P $A $F > /dev/null 2>&1
  cmp -s $O/$n.chk.out $O/$n.chkf.out || { echo "$n: CHECK FAILED (full against follow)"; continue; }
  t0=$(date +%s)
  bash runs/player.sh $G $S $O/$n.part.out $P $A $F --trace $O/$n.tr --tracex --srclog $O/$n.src > /dev/null 2>&1 && [ $(wc -l < $O/$n.part.out) -eq $G ] \
    && { mv $O/$n.part.out $O/$n.out; mv $O/$n.part.log $O/$n.log; echo "$n: $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M)), checks passed"; } || echo "$n: failed ($O/$n.part.log)"
done

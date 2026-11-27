#!/bin/bash
# cf/cf2.sh (networks agent 2026-11-23 23:15): arm (a) moved to the CPU path. The flight run of cf/arm.sh made 0.1 games per second
# (1,432 games in 4 hours), and dg2.sh on the CPU path made 0.9 per second on 2 cores. luck_dg2 with --cdanger 0 and no --cdgate plays as
# luck_cf, and its CPU path with no option already gave the base rows (dg_1/cpuoff.ok). Each arm is checked: full equals follow on 16 games.
cd /home/amipo/workspace/Glass-of-water/g2048
S=1; P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
D=/mnt/steamlibrary/g2048math/traces/reread/split28672_$S; O=/mnt/steamlibrary/g2048math/traces/reread/cf_$S; mkdir -p $O
export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_dg2 PLAYER_FLIGHT=0; unset PLAYER_DROP; G=$(( $(stat -c %s $P) / 8 )); F="--follow $D/base.tr:$D/base.out:30720"
[ -e /mnt/steamlibrary/g2048math/traces/reread/dg_1/cpuoff.ok ] || { echo "CHECK MISSING: dg_1/cpuoff.ok"; exit 3; }
for arm in cf0:0 cf005:0.005; do n=${arm%%:*}; p=${arm#*:}; [ -s $O/$n.out ] && continue; A="--cfull 30720:1:$p"
  bash runs/player.sh 16 $S $O/$n.cpu.chk.out $P $A > /dev/null 2>&1
  bash runs/player.sh 16 $S $O/$n.cpu.chkf.out $P $A $F > /dev/null 2>&1
  cmp -s $O/$n.cpu.chk.out $O/$n.cpu.chkf.out || { echo "$n: CHECK FAILED (full against follow)"; continue; }
  t0=$(date +%s)
  bash runs/player.sh $G $S $O/$n.part.out $P $A $F --trace $O/$n.tr --tracex --srclog $O/$n.src > /dev/null 2>&1 && [ $(wc -l < $O/$n.part.out) -eq $G ] \
    && { mv $O/$n.part.out $O/$n.out; mv $O/$n.part.log $O/$n.log; echo "$n: $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M)), checks passed"; } || echo "$n: failed ($O/$n.part.log)"
done

#!/bin/bash
# base arms 13 to 20 on the CPU, one after another at 3 threads (waits on result files only)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for sd in 13 14 15 16 17 18 19 20; do
  until grep -q "base seed $((sd - 1)):" $S/wpn_base_$((sd - 1)).txt 2>/dev/null; do sleep 60; done
  [ -e $S/pairstop ] && exit 0
  [ -e $S/wpn_base_$sd.txt ] && continue
  runs/qrun.sh net 3 10 --membound --shared f94:6 -- env PLAYER_DROP=rule G2048_TTBITS=14 G2048_LCBITS=16 bash $S/wpn.sh base $sd 1000 $S/pool_start.bin --fold > $S/wpn_base_$sd.txt 2>&1
done

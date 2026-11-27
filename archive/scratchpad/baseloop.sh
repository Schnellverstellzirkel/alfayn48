#!/bin/bash
# base arms of seeds 12 to 20 on the CPU, one at a time at 3 threads; pauses while a d21 reading is queued or running
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for sd in 12 13 14 15 16 17 18 19 20; do
  [ -e $S/pairstop ] && exit 0
  [ -e $S/wpn_base_$sd.txt ] && continue
  while pgrep -f "PLAYER_NET=/mnt/steamlibrary/g2048math/distill/d21_" >/dev/null; do sleep 30; done
  runs/qrun.sh net 3 10 --membound --shared f94:6 -- env PLAYER_DROP=rule G2048_TTBITS=14 G2048_LCBITS=16 bash $S/wpn.sh base $sd 1000 $S/pool_start.bin --fold > $S/wpn_base_$sd.txt 2>&1
done

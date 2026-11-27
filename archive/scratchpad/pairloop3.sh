#!/bin/bash
# seed pairs 11 to 20 after the CPU rule arm of seed 10: base arm on the CPU at once, rule arm on the flight once d20 has stopped
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q "rule seed 10:" $S/wpn_rule_10.txt 2>/dev/null; do sleep 30; done
for sd in 11 12 13 14 15 16 17 18 19 20; do
  [ -e $S/pairstop ] && exit 0
  [ -e $S/wpn_base_$sd.txt ] || nohup bash -c "runs/qrun.sh net 3 10 --membound --shared f94:6 -- env PLAYER_DROP=rule G2048_TTBITS=14 G2048_LCBITS=16 bash $S/wpn.sh base $sd 1000 $S/pool_start.bin --fold > $S/wpn_base_$sd.txt 2>&1" > /dev/null 2>&1 &
  while pgrep -f "train_gpu d20" >/dev/null; do sleep 60; done
  FQGB=10 bash $S/fq2.sh $S/wpn_rule_$sd.txt bash $S/wpn.sh rule $sd 1000 $S/pool_start.bin
done

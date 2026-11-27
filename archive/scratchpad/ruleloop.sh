#!/bin/bash
# rule arms of seeds 11 to 20 on the flight, each after its CPU base arm is done
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for sd in 11 12 13 14 15 16 17 18 19 20; do
  [ -e $S/pairstop ] && exit 0
  until grep -q "base seed $sd:" $S/wpn_base_$sd.txt 2>/dev/null; do sleep 60; done
  while pgrep -f "train_gpu d2" >/dev/null; do sleep 60; done
  FQGB=10 bash $S/fq2.sh $S/wpn_rule_$sd.txt bash $S/wpn.sh rule $sd 1000 $S/pool_start.bin
done

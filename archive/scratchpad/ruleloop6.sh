#!/bin/bash
# rule arms 12 to 20 on the flight back to back, not waiting for base arms (same seed, independent runs)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for sd in 12 13 14 15 16 17 18 19 20; do
  [ -e $S/pairstop ] && exit 0
  [ -e $S/wpn_rule_$sd.txt ] && continue   # done, or running on the CPU path
  FQGB=10 bash $S/fq2.sh $S/wpn_rule_$sd.txt bash $S/wpn.sh rule $sd 1000 $S/pool_start.bin
done

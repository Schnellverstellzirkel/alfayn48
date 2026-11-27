#!/bin/bash
# the whole player at rung 4 (player.conf) from empty, seeds 30001 and 30002, 500 games each, flight; paired with the rung-3 traces of the same seeds
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; T=$M/traces
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
for sd in 30001 30002; do
  runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 bash runs/player.sh 500 $sd $S/r4e_$sd.out $S/pool_start.bin > $S/r4e_$sd.q 2>&1
  r=$(python3 runs/luckfit.py $T/whole_s$sd.out --pair $S/r4e_$sd.out 2>&1 | tail -1); echo "seed $sd: $r" >> $S/r4e_fit.txt
  log "whole player rung 4 from empty, seed $sd (500 games, paired with the rung-3 traces), rung 4 minus rung 3: $r"
done
cat $T/whole_s3000{1,2}.out > $S/r4e_base.out; cat $S/r4e_3000{1,2}.out > $S/r4e_test.out
r=$(python3 runs/luckfit.py $S/r4e_base.out --pair $S/r4e_test.out 2>&1 | tail -1); echo "all: $r" >> $S/r4e_fit.txt
h=$(python3 runs/luckfit.py $S/r4e_test.out --line 2>&1 | tail -1); echo "head: $h" >> $S/r4e_fit.txt
log "**whole player rung 4 from empty, 1,000 games (seeds 30001 and 30002), paired with rung 3: $r. Rung 4 alone: $h**"
echo done

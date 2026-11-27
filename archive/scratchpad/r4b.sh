#!/bin/bash
# rung 4 against rung 3 in the whole player, seeds 8 and 9 (16384 pool, 1,000 paired games each, flight), then the pooled three-seed fit
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; P=$M/pools/leaf_f94_16384.bin
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
f() { runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$3 bash runs/player.sh 1000 $1 $2 $P > $2.q 2>&1; }
cp $S/r4_base.out $S/r4_base_7.out; cp $S/r4_test.out $S/r4_test_7.out
for sd in 8 9; do
  f $sd $S/r4_base_$sd.out runs/player.conf; f $sd $S/r4_test_$sd.out $S/player_r4.conf
  r=$(python3 runs/luckfit.py $S/r4_base_$sd.out --pair $S/r4_test_$sd.out 2>&1 | tail -1); echo "seed $sd: $r" >> $S/r4_fit.txt
  log "whole player, rung 4 minus rung 3, seed $sd (1,000 pairs from the 16384 pool, flight): $r"
done
cat $S/r4_base_{7,8,9}.out > $S/r4_base_all.out; cat $S/r4_test_{7,8,9}.out > $S/r4_test_all.out
r=$(python3 runs/luckfit.py $S/r4_base_all.out --pair $S/r4_test_all.out 2>&1 | tail -1); echo "all: $r" >> $S/r4_fit.txt
log "**whole player, rung 4 minus rung 3, seeds 7 to 9 pooled (3,000 pairs from the 16384 pool): $r**"
echo done

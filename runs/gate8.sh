#!/bin/bash
# Gate tests of the safe G = 8 table (MATH.md, "The gate"). Waits for the solver line, then self-test and a sweep of (theta, delta).
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math
until grep -q "^G = 8, sliding, safe goal" eval/sq3l_safe.txt; do sleep 20; done
nice -n 5 target/release/sq3play selftest $M/sq3_safe8.pol 8 200000 safe $M/sq3_safe8.val > eval/sq3play_selftest8.txt 2>&1
for td in 0:0 0:0.02 0:0.05 0:0.1 0.8:0.02 0.8:0.05 0.9:0.02 0:0.2; do
  nice -n 5 target/release/ladder_gate $M/combo_w64b.bin 8x6 2000 424242 1 8:$M/sq3_safe8.pol:$M/sq3_safe8.val:$td > eval/gate8_${td/:/_}.txt 2> /dev/null
done

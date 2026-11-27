#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
P="--pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 13 --poolmax 13"
for spec in "--ahead 3 --no4 2" "--ahead 6 --pcut 1e-2"; do
  r=$(target/release/rails 1000 77 --v 30 $spec $P 2>/dev/null | grep -E "reach 16384|reach 32768|mean length" | tr -s ' ' | tr '\n' ' ')
  echo "- $(date +%H:%M): techniques: pool marks: hand-set tables (rails --v 30) from 1,000 boards holding an 8192 (pool dump_v30_a4_min13.bin, seed 77), $spec: $r" >> JOURNAL.md
done

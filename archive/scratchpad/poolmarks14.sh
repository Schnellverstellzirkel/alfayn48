#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
P="--pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14"
for spec in "500 77 --ahead 3 --no4 2" "500 77 --ahead 6 --pcut 1e-2" "300 77 --ahead 6 --pcut 1e-3"; do
  r=$(target/release/rails $spec --v 30 $P 2>/dev/null | grep -E "reach 32768|mean length" | tr -s ' ' | tr '\n' ' ')
  echo "- $(date +%H:%M): techniques: pool marks: hand-set tables (rails --v 30) from boards holding a 16384 (pool dump_v30_a4_min13.bin), $spec: $r" >> JOURNAL.md
done

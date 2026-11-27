#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
for spec in "2000 1600 --ahead 3 --no4 2" "2000 1601 --ahead 4 --no4 2" "1000 1602 --ahead 5 --no4 2" "2000 1603 --ahead 3" "1000 1604 --ahead 6 --no4 2"; do
  s=$(date +%s); r=$(target/release/rails $spec --v 30 2>&1 | grep -E "reach  2048|reach  4096|reach  8192|reach 16384|reach 32768|mean length" | tr -s ' ' | tr '\n' ' ')
  echo "[$spec] $r $(( $(date +%s) - s )) s" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v30.out
done

#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
B="--v 13 --w11 0 --margin 1000"
for spec in "--ahead 3 --no4 2" "--ahead 3 --no4 3" "--ahead 2 --no4 2" "--ahead 4 --no4 2"; do
  s=$(date +%s); r=$(target/release/rails 2000 13 $B $spec 2>&1 | grep -E "reach  2048|reach  4096|reach  8192|reach 16384" | tr -s ' ' | tr '\n' ' ')
  echo "[$spec] $r $(( $(date +%s) - s )) s"
done

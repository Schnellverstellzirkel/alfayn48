#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
B="--v 13 --ahead 2 --w11 0 --margin 1000"
for spec in "" "--w2 0.5 --coff 0.9" "--w2 0.5 --coff 0.9 --cwhen 1" "--w2 0.5 --coff 1.0" "--w2 0.75 --coff 0.9"; do
  echo "[$spec] $(nice target/release/rails 8000 5 $B $spec 2>&1 | grep -E "reach  2048|reach  4096|reach  8192|reach 16384" | tr -s ' ' | tr '\n' ' ')"
done

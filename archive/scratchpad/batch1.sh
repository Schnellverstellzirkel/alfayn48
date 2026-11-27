#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
B="--v 13 --ahead 2 --w11 0 --margin 1000"
for spec in "" "--w2 0.5" "--w2 1" "--w2 0.1" "--w7 0.25" "--w7 1" "--w9 0.5" "--w8 2" "--w8 0.5" "--reopen" "--turnfill" "--coff 0.9" "--cwhen 1" "--wpair 1" "--wpair 0.25"; do
  echo "[$spec] $(nice target/release/rails 4000 2 $B $spec 2>&1 | grep -E "reach  2048|reach  4096|reach  8192|reach 16384" | tr -s ' ' | tr '\n' ' ')"
done

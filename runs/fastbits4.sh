#!/bin/bash
# Table sizes of the fast search path at 4-ply and 5-ply (class 1 of fast_bits in src/search.rs): moves per second
# on 6 threads for a few (transposition bits, leaf cache bits). Journal 2026-11-11.
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=30720 G2048_TIGHT=3 G2048_SKIPOLD=1
for cfg in "4 16 17 600" "4 17 19 600" "4 18 20 600" "4 18 22 600" "4 19 22 600" "5 16 17 60" "5 18 22 60" "5 19 23 60" "5 20 23 60"; do
  set -- $cfg
  echo "--- ${1}-ply, transposition 2^$2, leaf cache 2^$3"
  G2048_TTBITS=$2 G2048_LCBITS=$3 target/release/sbench $M/nets/bt_b.bin $M/pools/combo_w64b_16384.bin $1 $4 6 100 2>&1 | tail -n 3
done

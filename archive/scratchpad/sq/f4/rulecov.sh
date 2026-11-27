#!/bin/bash
# rulecov.sh (Lean 2026-11-27): the list rule against sqX (32740+), sq8y (32640+) and uni8q (31744 to 32640) on the 8,000 base games
# of the 500-game traces (seeds 30010 to 30025).
M=/mnt/steamlibrary/g2048math; T=$M/tgt_lean/release; TR=$(ls $M/traces/base/c_a81d905e0877_empty_500_300*.tr)
$T/dropstat rulecov $M/lean_sq/sqX 32740 32849 -- $TR
$T/dropstat rulecov $M/blk/sq8y 32640 32849 -- $TR
$T/dropstat rulecov $M/blk/uni8q 31744 32640 -- $TR

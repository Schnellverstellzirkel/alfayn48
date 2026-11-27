#!/bin/bash
# data agent 2026-11-23: a frame table as a reduced decision diagram (repr_mdd), small table then the 9-cell table
cd /home/amipo/workspace/Glass-of-water/g2048
for t in g7_14_13_12_11_10_8_7_7 g7_14_13_12_11_10_8_8; do /usr/bin/time -f "%e s %M KB" stdbuf -oL target/release/repr_mdd runs/tbspec/f94c_$t.txt /mnt/steamlibrary/g2048math/tb/f94ch_f94c_$t.pol /mnt/steamlibrary/g2048math/tb/f94ch_f94c_$t.val 2>&1 | grep --line-buffered -v "^placement"; done

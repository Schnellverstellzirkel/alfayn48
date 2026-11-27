#!/bin/bash
# data agent 2026-11-23: census of the record's masked stage boards in our rung 3 traces (4,500 games)
cd /home/amipo/workspace/Glass-of-water/g2048
for l in 4 3; do echo "== L $l"; /usr/bin/time -f "%e s %M KB" target/release/repr_reach $l /mnt/steamlibrary/g2048math/traces/r3_s*.bin; done

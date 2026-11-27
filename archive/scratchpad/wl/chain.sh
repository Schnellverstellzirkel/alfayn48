#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
/usr/bin/time -f "%e s %M KB" target/release/repr_chain /mnt/steamlibrary/g2048math/traces/r3_s*.bin

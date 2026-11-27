#!/bin/bash
# data agent: coded copies of every trace next to its raw file (NAME.bin -> NAME.rt2), each checked word for word
M=/mnt/steamlibrary/g2048math; B=/home/amipo/workspace/Glass-of-water/g2048/target_data2/release/repr_trace
for f in $M/traces/*.bin; do o=${f%.bin}.rt2; [ -s "$o" ] && continue; $B enc $f $o 19 && $B check $f $o || echo "FAILED $f"; done
du -ch $M/traces/*.rt2 | tail -1; du -ch $M/traces/*.bin | tail -1

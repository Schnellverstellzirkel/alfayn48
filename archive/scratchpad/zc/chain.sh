#!/bin/bash
# data agent: block-form copies of the other masked tables of THE player, one at a time, most lookups per GB first.
# Stops before a table when the data disk has under 60 GB free plus 1.5 times the table's size (coordinator's floor).
M=/mnt/steamlibrary/g2048math; B=/home/amipo/workspace/Glass-of-water/g2048/target_data2/release/repr_zconv
ulimit -n 65536
for t in st12i st11k st11j uni6x uni8q sq8y; do
  [ -f $M/blkz/$t/.done ] && continue
  free=$(df --output=avail -B1G $M | tail -1); need=$(du -s -B1G $M/blk/$t | cut -f1); need=$((need * 3 / 2 + 60))
  if [ $free -lt $need ]; then echo "STOP before $t: $free GB free, needs $need"; break; fi
  $B $M/blk/$t $M/blkz/$t 3 && touch $M/blkz/$t/.done || { echo "FAILED $t"; break; }
  df -h $M | tail -1
done

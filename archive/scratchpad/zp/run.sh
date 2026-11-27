#!/bin/bash
set -e
M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
ulimit -n 262144 2>/dev/null || ulimit -n 65536
cargo build --release --bin repr_zprobe --target-dir target_data 2>&1 | grep -E "^error|^warning: unused|Finished" -A3 | head -20
target_data/release/repr_zprobe $M/traces/r4_s30017.bin 2000000 3 --rel $M/blk/st11j $M/blk/sq8y $M/blk/uni8q $M/blk/st11k $M/blk/uni6x $M/blk/st13c $M/blk/st12i

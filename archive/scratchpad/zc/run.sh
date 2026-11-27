#!/bin/bash
set -e
M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
ulimit -n 65536
cargo build --release --bin repr_zconv --bin repr_zprobe --target-dir target_data 2>&1 | grep -E "^error|^warning|Finished" -A4 | head -30
mkdir -p $M/blkz
target_data/release/repr_zconv $M/blk/st13c $M/blkz/st13c 3
du -sh $M/blk/st13c $M/blkz/st13c

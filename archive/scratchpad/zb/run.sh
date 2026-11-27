#!/bin/bash
set -e
cd /home/amipo/workspace/Glass-of-water/g2048
cargo build --release --bin repr_zblock --target-dir target_data 2>&1 | grep -E "^error|Finished" -A3 | head
B=target_data/release/repr_zblock
$B /mnt/steamlibrary/g2048math/blk/st12i/F87 63
$B /mnt/steamlibrary/g2048math/blk/st11k/F83 62
$B /mnt/steamlibrary/g2048math/blk/uni8q/F8 115

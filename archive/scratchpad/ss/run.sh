#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
cargo build --release --bin repr_survsym --target-dir target_data2 2>&1 | grep -E "^error|Finished" -A5 | head
B=target_data2/release/repr_survsym; T=/mnt/steamlibrary/g2048math/traces/r4_s30017.bin
$B $T 200000 4 14
$B $T 100000 6 14

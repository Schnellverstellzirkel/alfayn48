#!/bin/bash
set -e
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/rt
M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
cargo build --release --bin repr_trace --target-dir target_data 2>&1 | grep -E "^(warning: unused|error)|Finished" | head -5
B=target_data/release/repr_trace
$B enc $M/traces/r3_s30009.bin $S/r3_s30009.rt
$B check $M/traces/r3_s30009.bin $S/r3_s30009.rt
zstd -19 -T1 -q -c $S/r3_s30009.rt | wc -c
zstd -3 -T1 -q -c $M/traces/r3_s30009.bin | wc -c

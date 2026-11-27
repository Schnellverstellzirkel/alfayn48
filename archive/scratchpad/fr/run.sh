#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math
cargo build --release --bin repr_framecheck --target-dir target_data2 2>&1 | grep -E "^error|Finished" -A6 | head -20
TB=""; for d in $M/tb/f94_*_g9_*.pol.done $M/tb/f94ch_*.pol.done $M/tb/f94_*_g8_*.pol.done $M/tb/f94_*_g7_*.pol.done; do [ -f "$d" ] || continue; p=${d%.done}; n=$(basename $p .pol); n=${n#f94ch_}; s=runs/tbspec/${n#f94_}.txt; [ -f "$s" ] || s=runs/tbspec/$n.txt; [ -f "$s" ] && TB="$TB --tb $s:$p"; done
target_data2/release/repr_framecheck $M/traces/r4_s30017.rt2 3000000 $TB

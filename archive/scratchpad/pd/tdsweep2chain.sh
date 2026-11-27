#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 2 3 --value 64 --est 300 -- env CARGO_BUILD_JOBS=2 cargo build --release --bin tdtrace --target-dir /mnt/steamlibrary/g2048math/tgt_net > $S/pd/build_tdexp5.txt 2>&1
strings /mnt/steamlibrary/g2048math/tgt_net/release/tdtrace | grep -q 'boards without a tie' || { echo "tdsweep: build failed" > $S/pd/tdsweep2.txt; exit 1; }
cp /mnt/steamlibrary/g2048math/tgt_net/release/tdtrace $S/pd/tdtrace_exp5
runs/qrun.sh net 2 7 --value 64 --est 900 -- $S/pd/tdsweep2.sh > $S/pd/tdsweep2.txt 2>&1

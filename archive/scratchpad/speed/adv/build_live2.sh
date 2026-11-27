#!/bin/bash
# architecture agent 2026-11-24: luck from the repo tree (the advisor behind G2048_CHAINSTORE, the clean exit of a client whose card thread ends), own target dir
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
cd /home/amipo/workspace/Glass-of-water/g2048 && CARGO_TARGET_DIR=$S/target_live_tape cargo build --release --offline -j 1 --bin luck --bin chainstore 2>&1 | grep -E "^error|Finished" | head -20
md5sum $S/target_live_tape/release/luck

#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048 && CARGO_TARGET_DIR=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/target_live_tape cargo build --release --offline -j 2 --bin archcal 2>&1 | grep -E "^(error|warning: unused)|Finished|^  -->" | head -20

#!/bin/bash
# csbuild.sh (architecture agent, 2026-11-24): the chain store module, its builder and the lab copy of minitail, in the small crate cslab
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/cslab && CARGO_TARGET_DIR=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tgt_cslab nice cargo build --release --offline -j 2 --bin chainstore --bin minitail_cs 2>&1 | grep -E '^(error|warning)|Finished' -A9 | grep -v "^--" | head -80

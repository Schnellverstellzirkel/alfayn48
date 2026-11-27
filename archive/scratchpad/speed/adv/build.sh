#!/bin/bash
# architecture agent 2026-11-24: build luck with the chain-store advisor (crate_adv, own target dir)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
cd $S/crate_adv && CARGO_TARGET_DIR=$S/tgt_adv cargo build --release --offline -j ${JOBS:-1} --bin luck --bin chainstore 2>&1 | grep -E "^(error|warning)|-->|Finished|^\s+\|" | grep -E "^error|Finished" -A 6 | head -60
md5sum $S/tgt_adv/release/luck

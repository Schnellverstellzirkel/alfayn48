#!/bin/bash
# b.sh TAG : build luck into target_opt/s1 and keep a copy of the binary as s1/bin/TAG/luck
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
CARGO_TARGET_DIR=/home/amipo/workspace/Glass-of-water/g2048/target_opt/s1 taskset -c 2,3 cargo build --release -j2 --bin luck 2>&1 | grep -E "^(error|warning: unused)|Finished|-->" | head -20
[ ${PIPESTATUS[0]} -eq 0 ] || exit 1
mkdir -p $S/s1/bin/$1; cp target_opt/s1/release/luck $S/s1/bin/$1/luck; md5sum src/bin/luck.rs | cut -c1-8

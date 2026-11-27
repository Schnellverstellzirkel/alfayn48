#!/bin/bash
# architecture agent 2026-11-26 09:10: luck_v40c from the repo luck.rs 2a0328b7 (my ENVUM-through-uadv patch, tech A's DEATHVETO and S3VETO), own target dir
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048 && CARGO_TARGET_DIR=$S/target_live_tape cargo build --release --offline -j 1 --bin luck 2>&1 | grep -E "^error|Finished" | head -20
m=$(md5sum src/bin/luck.rs | cut -c1-8); [ "$m" = 2a0328b7 ] || { echo "build_v40: luck.rs changed during the build ($m)"; exit 3; }
cp $S/target_live_tape/release/luck $A/luck_v40c.new && mv $A/luck_v40c.new $A/luck_v40c; md5sum $A/luck_v40c

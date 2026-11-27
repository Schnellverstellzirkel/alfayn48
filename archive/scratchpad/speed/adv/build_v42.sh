#!/bin/bash
# architecture agent 2026-11-26 21:50: luck_v42 = the repo luck.rs 79129eb3 (luck_v40's 2a0328b7 plus --stopmore and G2048_TAILGUARD, both off by
# default) with one change: G2048_ENVUM is allowed with G2048_BLIST=I:live. Built from a copy of the crate in bl42/ (the repo is not touched).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd $S/bl42 && CARGO_TARGET_DIR=$S/bl42/target cargo build --release --offline -j 1 --bin luck 2>&1 | grep -E "^error|Finished" | head -20
[ -x $S/bl42/target/release/luck ] || { echo "build_v42: no binary"; exit 3; }
cp $S/bl42/target/release/luck $M/bin/luck_v42.new && mv $M/bin/luck_v42.new $M/bin/luck_v42; md5sum $M/bin/luck_v42

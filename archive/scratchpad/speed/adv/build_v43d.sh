#!/bin/bash
# architecture agent 2026-11-27 13:35: luck_v43d = luck_v43c plus G2048_FLIGHTMAX (default 2^21): the requests merged into one flight stop before their
# weight (1 a node, 8 per empty cell of a depth-2 node) passes it, which bounds every buffer sized by the flight; G2048_GPUGATHER (test only). Crate copy bl43d/.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
rm -f $S/bl43d/target/release/luck; cd $S/bl43d && CARGO_TARGET_DIR=$S/bl43d/target cargo build --release --offline -j 1 --bin luck 2>&1 | grep -E "^error|Finished" | head -20
[ -x $S/bl43d/target/release/luck ] || { echo "build_v43d: no binary"; exit 3; }
cp $S/bl43d/target/release/luck $M/bin/luck_v43d.new && mv $M/bin/luck_v43d.new $M/bin/luck_v43d; md5sum $M/bin/luck_v43d

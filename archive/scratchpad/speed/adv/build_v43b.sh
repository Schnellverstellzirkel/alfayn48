#!/bin/bash
# architecture agent 2026-11-27 10:00: luck_v43b = luck_v42 (bl42: repo luck.rs 79129eb3 with the ENVUM/BLIST assert) plus one change in src/fastgpu.rs (v43b, 10:25: no 1/8 headroom):
# the flight buffers db, dv, dfz sized to the request rounded up to 2^20 nodes (flight_cap), not to the next power of two. Crate copy bl43b/.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
rm -f $S/bl43b/target/release/luck; cd $S/bl43b && CARGO_TARGET_DIR=$S/bl43b/target cargo build --release --offline -j 1 --bin luck 2>&1 | grep -E "^error|Finished" | head -20
[ -x $S/bl43b/target/release/luck ] || { echo "build_v43b: no binary"; exit 3; }
cp $S/bl43b/target/release/luck $M/bin/luck_v43b.new && mv $M/bin/luck_v43b.new $M/bin/luck_v43b; md5sum $M/bin/luck_v43b

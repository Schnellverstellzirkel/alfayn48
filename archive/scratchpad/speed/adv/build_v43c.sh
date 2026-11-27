#!/bin/bash
# architecture agent 2026-11-27 11:20: luck_v43c = luck_v43b plus G2048_HASHEXACT (default 1): the hash table of a part that holds only some of the children made on
# the card is sized from the exact count of its empty cells (the ch_ecnt scan, run before the sizing), not from all the children of the request; FLIGHTLOG names every buffer growth. Crate copy bl43c/.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
rm -f $S/bl43c/target/release/luck; cd $S/bl43c && CARGO_TARGET_DIR=$S/bl43c/target cargo build --release --offline -j 1 --bin luck 2>&1 | grep -E "^error|Finished" | head -20
[ -x $S/bl43c/target/release/luck ] || { echo "build_v43c: no binary"; exit 3; }
cp $S/bl43c/target/release/luck $M/bin/luck_v43c.new && mv $M/bin/luck_v43c.new $M/bin/luck_v43c; md5sum $M/bin/luck_v43c

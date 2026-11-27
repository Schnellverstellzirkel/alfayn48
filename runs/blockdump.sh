#!/bin/bash
# runs/blockdump.sh WEIGHTS PLY TAG SUM:G:K...: from the arrival pool at 31744, the first board of each game with a
# tile sum of SUM or more on which the tiles 2^G and above are K distinct tiles (entry boards of the blocks game
# (G, K), src/relax.rs). Boards in pools/TAG_SUM_G_K.bin, game numbers in .idx. Table rule from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; W=$1; PLY=$2; TAG=$3; shift 3
for spec in "$@"; do IFS=: read S G K <<< "$spec"
  target/release/luck "$W" 8x6 3686 7 "$PLY" --pool $M/pools/f94_3ply_31744.bin --lazy --dump $S $M/pools/${TAG}_${S}_${G}_${K}.bin --blocks $G:$K | tail -1 | cut -c1-200
done

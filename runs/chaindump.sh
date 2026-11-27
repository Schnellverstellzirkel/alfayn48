#!/bin/bash
# runs/chaindump.sh WEIGHTS PLY TAG: from the arrival pool at 31744, the first board of each game on which the tiles
# 2^G and above are the full chain 2^G .. 2^14 (G = 6, 7, 8, 9). Boards in pools/TAG_chainG.bin, game numbers in .idx.
# These are the entry boards of the relaxed exact tables (src/bin/relax.rs). Table rule from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math
for G in 6 7 8 9; do
  target/release/luck "$1" 8x6 3686 7 "$2" --pool $M/pools/f94_3ply_31744.bin --lazy --dump $(( 32768 - (1 << G) )) $M/pools/$3_chain$G.bin --chain $G | tail -1
done

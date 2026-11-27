#!/bin/bash
# techniques agent A, 2026-11-21: block-state data for the networks agent's block-state TD (not headline bids). Whole player (CPU),
# 500 games from the 16384 pool (pools/leaf_f94_16384.bin entries 0 to 499, chunks of 250), seed 41 (chunk 0 pairs with off0 of open.sh).
# (a) --topen 16384:18432:0.05:3   (b) G2048_LEAFBLK=1000000:16384:32768 (the forcing arm). Traces with afterstates in M/traces.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_open; M=/mnt/steamlibrary/g2048math; T=$M/traces
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_open
for c in 0 1; do
  runs/player.sh 250 41 $D/o5_$c.out $D/pc$c.bin --blockstat --trace $T/blkopen5_c$c.bin --tracex --topen 16384:18432:0.05:3 > $D/o5_$c.txt 2>&1
  G2048_LEAFBLK=1000000:16384:32768 runs/player.sh 250 41 $D/fb_$c.out $D/pc$c.bin --blockstat --trace $T/blkforce_c$c.bin --tracex > $D/fb_$c.txt 2>&1
done
echo "blk2: done"

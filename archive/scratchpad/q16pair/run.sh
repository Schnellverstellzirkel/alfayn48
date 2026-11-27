#!/bin/bash
# data agent: paired screen of the 16-bit quadratic f94 (decoded to f32) against f94, the whole player of player.conf,
# 16384 pool, two seeds of 1000 games, arms in turn. Same binary (luck_v22), same seeds, so game i is paired.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/q16pair
M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
P=$M/pools/leaf_f94_16384.bin
for seed in 4101 4102; do
  bash runs/player.sh 1000 $seed $S/a_$seed.out $P | tail -2
  PLAYER_NET=$M/nets/f94_q16dec.bin bash runs/player.sh 1000 $seed $S/b_$seed.out $P | tail -2
  python3 runs/luckfit.py $S/a_*.out --pair $S/b_*.out
done

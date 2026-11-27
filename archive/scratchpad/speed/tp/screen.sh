#!/bin/bash
# screen.sh THREADS GAMES ROUNDS OUT VARIANT..: the game-order bench per variant, in alternation
T=$1; G=$2; R=$3; O=$4; shift 4; : > $O
for r in $(seq $R); do for v in "$@"; do
  RAYON_NUM_THREADS=$T /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/tabbench_$v /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/e20_r6_f.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_e20.txt /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_p14_500.bin --stages 11,12,13,14 --sums 10240,12288,14336,15360,20480,24576,26624,28672,29696,30720,31232,31744,32256,32512,32768 --ahead 6 --pcut 1e-2 --games $G --seed 5 2>&1 | sed -E "s/.*calls, ([0-9.]+) ms per call.*checksum ([0-9a-f]+).*/$v \1 \2/" >> $O
done; done

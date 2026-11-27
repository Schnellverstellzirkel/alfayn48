#!/bin/bash
# cutc.sh: count what a Star1 cut would skip in the whole player at rung 4 (runs/player.conf), 100 games of the 16384 pool, seed 7, CPU path.
# Pass 1: the sound bound U = j (ts + 4j) + vmax; it also records the largest M per depth. Pass 2: the oracle bound (that largest M).
# The counter changes no value: each output must equal r4_p1a.out of the card slot (d7064bb7dc56).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
G2048_CUT=sound PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_cutc /usr/bin/time -f "sound pass: %e s wall" bash runs/player.sh 100 7 $N/cut_sound.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked"
grep -h "cut mode\|cut counter" $N/cut_sound.log | cut -c1-600
cmp $N/r4_p1a.out $N/cut_sound.out && echo "sound pass: same bytes as the player" || echo "sound pass: DIFFERENT"
MX=$(grep -h "cut mode" $N/cut_sound.log | sed 's/.*max M by child depth //' | tr -d ' ')
echo "oracle bounds by child depth: $MX"
G2048_CUT=oracle G2048_CUTMAX=$MX PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_cutc /usr/bin/time -f "oracle pass: %e s wall" bash runs/player.sh 100 7 $N/cut_oracle.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked"
grep -h "cut mode" $N/cut_oracle.log | cut -c1-600
cmp $N/r4_p1a.out $N/cut_oracle.out && echo "oracle pass: same bytes as the player" || echo "oracle pass: DIFFERENT"

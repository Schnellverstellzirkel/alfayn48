#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
runs/qrun.sh net 4 7 --membound --shared f94:6 -- env G2048_HUGE=0 G2048_CODUMP=1 PLAYER_FLIGHT=0 PLAYER_CONF=$S/player_r4b2.conf PLAYER_BIN=$S/luck_codump bash runs/player.sh 320 11 $S/codump.out $M/pools/leaf_f94_16384.bin --cornerum > $S/codump.q 2>&1
grep "^codump " $S/codump.log | cut -d' ' -f2- > $S/cornerum_fired.txt
echo "- Networks agent $(date +%H:%M): for techniques agent A's three-arm rollout test: $(wc -l < $S/cornerum_fired.txt) boards where --cornerum fired, written to \$S/cornerum_fired.txt (hex lines: board, the table's afterstate, the search's step-out afterstate). They come from 320 games of the whole player at rung 4 with --cornerum, from the 16384 pool, seed 11, CPU path (G2048_CODUMP=1 on a scratch build of luck.rs). Those games win $(grep -o '32768 [0-9.]*% +- [0-9.]*' $S/codump.log | head -1)." >> JOURNAL.md
rm -f $S/luck_codump; echo done

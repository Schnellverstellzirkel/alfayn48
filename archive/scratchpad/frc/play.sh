#!/bin/bash
# forced games (networks agent 2026-11-23, tunnel recipe THEORY 9.47): f94 with plain rung-3 search plays from d8 start boards
# (frc/d8start.bin: the first board of each d8 game at tile sum 1024, 2048, 4096, 8192, 12288), traced, as a card client of the shared f94 copy.
# play.sh PART SEED
cd /home/amipo/workspace/Glass-of-water/g2048; . runs/player.conf
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/frc
n=$(( $(stat -c %s $D/p$1.bin) / 8 ))
env G2048_HUGE=0 G2048_GPUW=$(runs/gpuw_server.sh path f94) G2048_GPUCHUNK=131072 $BIN /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $n $2 4 --pool $D/p$1.bin --plyempty 0:5,1:5,2:5 --cprob 0.05 --gpuflight 256 --out $D/f$1.out --trace $D/f$1.tr --tracex > $D/f$1.log 2>&1
echo "part $1: $(wc -l < $D/f$1.out) games, $(awk '{s+=$1} END {print s}' $D/f$1.out) won | exit $?"

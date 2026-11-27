#!/bin/bash
# rec.sh SEED GAMES: the whole player from the 31744 arrival boards, every board to move and the board after its move written (luck --trace --tracex)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
PLAYER_BIN=$S/luck_tabplay7 bash runs/player.sh $2 $1 $S/rec_$1.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin --trace $S/td/master_$1.bin --tracex 2>&1 | grep -E "luck-adjusted" | cut -c1-200
ls -la $S/td/master_$1.bin | awk '{print $5}'

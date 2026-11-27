#!/bin/bash
# slot_fz.sh: the card checks of the freeze flight (net/luck_fzflight_fake, no G2048_FAKEGPU), in the networks agent's slot:
# (a) 32 games of the 31744 pool against fzlo5_s7.out; (b) the whole player without a freeze against prof1.out (CPU path, v17);
# (c) 32 games from an empty board, seed 3, the final form, against ref32_fzrel5.out (when it exists)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; P=$S/..; N=$S/net; M=/mnt/steamlibrary/g2048math; B=$N/luck_fzflight_fake
cd /home/amipo/workspace/Glass-of-water/g2048
nvidia-smi --query-gpu=memory.used,memory.total --format=csv,noheader
BIN=$B $N/fz1.sh gpu
PLAYER_BIN=$B /usr/bin/time -f "player flight: %e s wall, %U s user" bash runs/player.sh 32 31 $N/slot_player.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 2>&1 | grep -E "wall|failed|panicked" | cut -c1-150
cmp $N/prof1.out $N/slot_player.out && echo "player flight: same bytes as prof1.out (no freeze)" || echo "player flight: DIFFERENT"
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
/usr/bin/time -f "empty flight: %e s wall, %U s user" $B $M/nets/j11_ema_f94.bin 8x6 32 3 5 --plyempty 0:6,1:6,2:6 --cprob 0.05 --fold --tfreeze 7:4:0:4:99999999:128 --gpuflight 256 --out $N/slot_empty.out > $N/slot_empty.log 2>&1
tail -1 $N/slot_empty.log | cut -c1-150
R=$P/tech_runs/ref32_fzrel5.out; if [ -f $R ]; then cmp $R $N/slot_empty.out && echo "empty flight: same bytes as ref32_fzrel5.out" || echo "empty flight: DIFFERENT"; else echo "empty flight: no reference yet"; fi

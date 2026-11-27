#!/bin/bash
# slot_fz2.sh: the rebuilt freeze flight (net/luck_fzflight2, live luck.rs with --tfplus): --tfplus 1 form, CPU path against the card,
# 32 games of the 31744 pool, seed 7; then the 31744 fzlo5 check and the whole player without a freeze with this binary
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; P=$S/..; N=$S/net; M=/mnt/steamlibrary/g2048math; B=$N/luck_fzflight2
cd /home/amipo/workspace/Glass-of-water/g2048
( export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  for m in cpu gpu; do X=""; [ $m = gpu ] && X="--gpuflight 256"
    /usr/bin/time -f "tfplus $m: %e s wall, %U s user" $B $M/nets/j11_ema_f94.bin 8x6 32 7 4 --pool $P/pl_31744.bin --plyempty 0:5,1:5,2:5 --cprob 0.05 --tfreeze 7:4:0:4:99999999:128 --tfplus 1 $X --out $N/tfp_$m.out > $N/tfp_$m.log 2>&1; tail -1 $N/tfp_$m.log | cut -c1-100; done
  grep -h "tfreeze\|tfplus" $N/tfp_cpu.log | cut -c1-120
  cmp $N/tfp_cpu.out $N/tfp_gpu.out && echo "tfplus: the card gives the same bytes as the CPU path" || echo "tfplus: DIFFERENT" )
BIN=$B $N/fz1.sh gpu
PLAYER_BIN=$B /usr/bin/time -f "player flight: %e s wall, %U s user" bash runs/player.sh 32 31 $N/slot_player2.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 2>&1 | grep -E "wall|failed|panicked" | cut -c1-150
cmp $N/prof1.out $N/slot_player2.out && echo "player flight: same bytes as prof1.out (no freeze)" || echo "player flight: DIFFERENT"

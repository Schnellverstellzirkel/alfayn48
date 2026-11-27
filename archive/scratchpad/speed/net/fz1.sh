#!/bin/bash
# fz1.sh MODE: the freeze flight build (net/luck_fzflight) on 32 games of the techniques agent's 31744 run (seed 7, fzlo5 flags);
# MODE cpu = CPU path, gpu = --gpuflight 256. Compares with the first 32 games of tech_runs/fzlo5_s7.out.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; P=$S/..; N=$S/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
X=""; case $1 in gpu|fake) X="--gpuflight 256";; esac; [ "$1" = fake ] && export G2048_FAKEGPU=1
/usr/bin/time -f "fz1 $1: %e s wall, %U s user" ${BIN:-$N/luck_fzflight} $M/nets/j11_ema_f94.bin 8x6 32 7 5 --pool $P/pl_31744.bin --plyempty 0:6,1:6,2:6 --cprob 0.05 --fold --tfreeze 7:4:0:4:32640 $X --out $N/fz1_$1.out > $N/fz1_$1.log 2>&1
tail -1 $N/fz1_$1.log | cut -c1-120
head -32 $P/tech_runs/fzlo5_s7.out > $N/fz1_ref.out
cmp $N/fz1_ref.out $N/fz1_$1.out && echo "fz1 $1: same bytes as the first 32 games of fzlo5_s7.out" || echo "fz1 $1: DIFFERENT"

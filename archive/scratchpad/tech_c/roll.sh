#!/bin/bash
# roll.sh BIN POOL NAME GAMES SEED SPEC CPROB [extra]: games from POOL with the given player (CPU unless --gpuflight in extra)
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
C=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c
BIN=$1; POOL=$2; N=$3; G=$4; SEED=$5; SPEC=$6; CP=$7; shift 7
/usr/bin/time -f "cpu %U s wall %e s maxrss %M kB" $BIN /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $G $SEED $SPEC --pool $POOL --cprob $CP --fold --out $C/runs/$N.out "$@" > $C/runs/$N.log 2>&1
tail -2 $C/runs/$N.log

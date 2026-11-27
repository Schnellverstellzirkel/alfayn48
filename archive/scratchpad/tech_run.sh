#!/bin/bash
# techniques agent: tech_run.sh BIN NAME GAMES SEED [extra luck options]: rung-3 table-free player (f94) from the 31744 pool
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
BIN=$1; N=$2; G=$3; SEED=$4; shift 4
POOL=${POOL:-/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pl_31744.bin}
/usr/bin/time -f "cpu %U s wall %e s" $BIN /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $G $SEED ${TPLY:-4} --pool $POOL --plyempty ${TPE:-0:5,1:5,2:5} --cprob ${TCP:-0.05} --fold --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$N.out "$@" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$N.log 2>&1
tail -4 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$N.log

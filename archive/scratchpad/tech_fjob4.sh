#!/bin/bash
# techniques agent: empty-board freeze readings on the GPU flight (v20), 1,000 games each, seed 3. BIN = the flight build.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
BIN=${BIN:-/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_luck_corner}; SEED=${SEED:-3}
run() { N=$1; shift; /usr/bin/time -f "cpu %U s wall %e s" $BIN /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1000 $SEED 4 --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold --gpuflight 256 --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$N.out "$@" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$N.log 2>&1; grep "plain count" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$N.log; }
run fcorner_s$SEED --tcorner 16384:24576:200:14; grep tcorner /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/fcorner_s$SEED.log

#!/bin/bash
# techniques agent: --tsteer 1024:2048 on the flight (luck_v22), 903 games (one per pool board), seed 7, from the 30720 entries
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for a in "fbase_p30" "fts1024_60 --tsteer 1024:2048:60" "fts1024_200 --tsteer 1024:2048:200"; do set -- $a; n=$1; shift
  /usr/bin/time -f "cpu %U s wall %e s" /mnt/steamlibrary/g2048math/bin/luck_v22 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 903 7 4 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_p30720.bin --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold --gpuflight 256 --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$n.out "$@" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$n.log 2>&1
  grep "plain count" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_runs/$n.log; done

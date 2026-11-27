#!/bin/bash
# prof28.sh: profile of the whole player at rung 4 with G2048_UMFORCED=1, 8 games of entry_28672, seed 11, 2 threads, CPU only:
# (a) the CPU path (PLAYER_FLIGHT=0) and (b) the flight with the CPU stand-in for the card (G2048_FAKEGPU=1)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_frozen.conf G2048_UMFORCED=1
PROF_OUT=$N/perf_cpu.data PLAYER_FLIGHT=0 PLAYER_BIN=$N/prof_wrap.sh /usr/bin/time -f "cpu path: %e s wall, %U s user" bash runs/player.sh 8 11 $N/prof_cpu.out $M/pools/entry_28672.bin
PROF_OUT=$N/perf_fake.data G2048_FAKEGPU=1 PLAYER_BIN=$N/prof_wrap.sh /usr/bin/time -f "fake flight: %e s wall, %U s user" bash runs/player.sh 8 11 $N/prof_fake.out $M/pools/entry_28672.bin
for T in cpu fake; do echo "== $T"; perf report -i $N/perf_$T.data --no-children --sort sym -q --percent-limit 0.5 2>/dev/null | head -40 | cut -c1-150; done

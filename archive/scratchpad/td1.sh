#!/bin/bash
# td1.sh (networks agent 2026-11-21): TD(0) of the 12-table f94 (table 5 cloned to 11 for the loose 28672-30720 boards) over the r3 and r4 traces, window 28672 up (65536: table 10 also holds the boards above 32768 without a 32768)
. /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td_env.sh
for eta in 0.003 0.01; do
  /mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/td12_base.bin 8x6 /mnt/steamlibrary/g2048math/nets/td12_eta$eta.bin --tables 4,6,7,8,9,10,11 --lo 28672 --hi 65536 --eta $eta --epochs 3 --h1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab_ho.bin --h2 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/h2.txt /mnt/steamlibrary/g2048math/traces/r3_s*.bin /mnt/steamlibrary/g2048math/traces/r4_s*.bin
done

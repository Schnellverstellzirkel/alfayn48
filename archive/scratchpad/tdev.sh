#!/bin/bash
. /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td_env.sh
for n in base eta0.003 eta0.01; do
  echo "== $n"
  G2048_H2DUMP=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/h2dump_$n.txt /mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/td12_$n.bin 8x6 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td_ev_out.bin --tables 4,6,7,8,9,10,11 --lo 28672 --hi 65536 --epochs 0 --h1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab_ho.bin --h2 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/h2.txt /mnt/steamlibrary/g2048math/traces/r3_s*.bin /mnt/steamlibrary/g2048math/traces/r4_s*.bin | grep -v afterstates
  rm -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td_ev_out.bin
done

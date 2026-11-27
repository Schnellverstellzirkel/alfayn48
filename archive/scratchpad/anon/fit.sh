#!/bin/bash
# anon fit (networks agent 2026-11-23): one-table 8x6 net from zero, MC win target, plain segments against anonymous-big-tile segments
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/anon
unset G2048_SUMSPLIT G2048_TIGHT G2048_TMAP
export G2048_TDWIN=1000000 G2048_TDWINMC=1 G2048_TDLOAD=0
for k in seg anon11; do echo "== $k"
  /mnt/steamlibrary/g2048math/tgt_net/release/tdtrace $D/zero1.bin 8x6 /dev/null --tables 0 --lo 0 --hi 1099511627776 --eta 0.02 --epochs 6 $(ls $D/${k}_r4_s300*.bin | grep -v s30003) m:$D/${k}_r4_s30003.bin 2>&1 | grep "games,\|before\|epoch\|held-out records"
done

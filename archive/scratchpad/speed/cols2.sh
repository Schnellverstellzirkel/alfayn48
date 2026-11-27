#!/bin/bash
# cols2.sh TRACE PREFIX [GAMES3]: every candidate column of the test: the player's network first (it writes the policy), then the win network
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
T=$1; P=$2; L="flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock"
$L /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol $T $M/nets/j11_ema_f94.bin 8x6 u2 ${P}_u2.col --dump ${P}_u2.dump --policy ${P}.policy 2>&1 | grep "^luckcol\|panick\|error"
for m in v1 v2 pv1 pv2; do $L /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol $T weights/x19x.bin 8x6 $m ${P}_$m.col --dump ${P}_$m.dump --policyin ${P}.policy 2>&1 | grep "^luckcol\|panick\|error"; done
[ -n "$3" ] && $L /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol $T weights/x19x.bin 8x6 v3 ${P}_v3.col --dump ${P}_v3.dump --games $3 2>&1 | grep "^luckcol\|panick\|error"

#!/bin/bash
# tune.sh GAMES "K frac wait_us" ...: the plain late test with games in flight, one line per setting
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
G=$1; shift
for c in "$@"; do set -- $c; K=$1; export G2048_FLIGHT_FRAC=$2 G2048_FLIGHT_WAIT_US=$3
/usr/bin/time -f "   K $K frac $2 wait $3: %e s wall, %U s user, %S s sys" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/${BIN:-luck_t1} $M/nets/j11_ema_f94.bin 8x6 $G 3 3 --pool $M/pools/f94_3ply_31744.bin --lazy --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tune_$K.out --gpuflight $K $EXTRA 2>&1 | grep -E "gpuflight:|wall" | sed 's/luck | --gpuflight: //' | cut -c1-200; md5sum /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tune_$K.out | cut -c1-8; done

#!/bin/bash
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
perf record -o /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gf.perf -F 1500 -g /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/${BIN:-luck_t1} $M/nets/j11_ema_f94.bin 8x6 1000 3 3 --pool $M/pools/f94_3ply_31744.bin --lazy --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gfperf.out --gpuflight 256 > /dev/null 2>&1
perf report -i /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gf.perf --stdio --no-children 2>/dev/null | grep -E "^ +[0-9]+\.[0-9]+%" | head -28 | cut -c1-150

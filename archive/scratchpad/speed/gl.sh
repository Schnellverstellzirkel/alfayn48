#!/bin/bash
# gl.sh GAMES SEED: luck and gpuluck on the same plain test, the two --out files compared
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
A="$M/nets/j11_ema_f94.bin 8x6 $1 $2 3 --pool $M/pools/f94_3ply_31744.bin"
[ -z "$NOLUCK" ] && /usr/bin/time -f "luck: %e s wall, %U s user" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_p $A --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gl_luck_$1_$2.out --lazy 2>&1 | grep -E "^luck" | tail -2 | cut -c1-230
/usr/bin/time -f "gpuluck: %e s wall, %U s user" flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gpuluck $A --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gl_gpu_$1_$2.out 2>&1 | grep -E "^luck|^gpuluck|panick|error" | cut -c1-330
cmp /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gl_luck_$1_$2.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gl_gpu_$1_$2.out && echo "the two --out files are the same bytes ($(wc -l < /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gl_gpu_$1_$2.out) games)"

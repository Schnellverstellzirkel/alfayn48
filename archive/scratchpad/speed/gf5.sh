#!/bin/bash
# gf1.sh GAMES SEED [extra luck options]: luck and luck --gpuflight on the late boards, the two --out files compared
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
G=$1; SD=$2; shift 2
A="$M/nets/j11_ema_f94.bin 8x6 $G $SD 3 --pool $M/pools/f94_3ply_31744.bin --lazy $*"
/usr/bin/time -f "cpu: %e s wall, %U s user" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_ref4 $A --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gf1_cpu.out 2>&1 | grep -E "^luck \| /|^cpu|panick" | cut -c120-330
/usr/bin/time -f "gpuflight: %e s wall, %U s user" flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_t5 $A --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gf1_gpu.out --gpuflight ${K:-256} 2>&1 | grep -E "^luck \| /|^luck \| --gpuflight|^gpuflight|panick|error" | cut -c1-330 | sed 's/^luck | \/mnt.*games | seed/... seed/'
cmp /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gf1_cpu.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gf1_gpu.out && echo "same --out bytes ($G games, options: $*)"

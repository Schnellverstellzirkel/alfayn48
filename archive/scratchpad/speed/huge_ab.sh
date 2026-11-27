#!/bin/bash
# luck with --lazy, 4 KiB pages against the default: CPU time, wall, and the huge pages the process really got
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
run() { tag=$1; shift
  /usr/bin/time -f "$tag: %e s wall, %U s user, %S s sys" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_ref $M/nets/j11_ema_f94.bin 8x6 ${G:-300} 3 3 --pool $M/pools/f94_3ply_31744.bin --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/huge_$tag.out --lazy > /dev/null 2> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/huge_$tag.err &
  sleep ${W:-6}; p=$(pgrep -n -x luck_ref); echo "$tag: $(grep -E '^Rss|AnonHuge' /proc/$p/smaps_rollup | tr -s ' ' | tr '\n' ' ')"; wait; tail -1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/huge_$tag.err; }
G2048_HUGE=0 run small
run default
cmp -s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/huge_small.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/huge_default.out && echo "same output file" || echo "output files differ"

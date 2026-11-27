#!/bin/bash
# fold1.sh GAMES SEED [extra luck options]: luck before the scripts, and luck after them with nothing, --fold, --fold --gpuflight
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
G=$1; SD=$2; shift 2
A="$M/nets/j11_ema_f94.bin 8x6 $G $SD 3 --pool $M/pools/f94_3ply_31744.bin --lazy $*"
r() { tag=$1; bin=$2; shift 2; /usr/bin/time -f "$tag: %e s wall, %U s user" $bin $A --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/fold1_$tag.out "$@" 2>&1 | grep -E "^luck \| /|^luck \| --gpuflight|^$tag:|panick|error|^--fold" | sed 's/^luck | \/mnt.*(plain count) |/   play:/' | cut -c1-200; }
r before /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_ref4
r after /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_fold
r fold /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_fold3 --fold
[ -z "$NOGPU" ] && r foldgpu /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_fold3 --fold --gpuflight 256
for t in after fold foldgpu; do [ -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/fold1_$t.out ] && { cmp -s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/fold1_before.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/fold1_$t.out && echo "$t: same --out bytes as before" || echo "$t: DIFFERENT"; }; done

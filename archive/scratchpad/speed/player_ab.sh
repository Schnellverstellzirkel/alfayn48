#!/bin/bash
# the full player on the same 256 games, with the default page advice and with G2048_HUGE=0: time, CPU, pages, same output?
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
run() { tag=$1; awk '{printf "%s o9:%d o10:%d | ", $4, $14, $15}' /proc/buddyinfo; echo
  ( sleep 45; p=$(pgrep -n -x luck_p); [ -n "$p" ] && echo "$tag after 45 s: $(grep -E '^Rss|AnonHuge' /proc/$p/smaps_rollup | tr -s ' ' | tr '\n' ' ')" ) &
  PLAYER_BIN=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_p /usr/bin/time -f "$tag: %e s wall, %U s user, %S s sys" bash runs/player.sh 256 31 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/player_$tag.out $M/pools/leaf_f94_16384.bin 2>&1 | tail -4 | cut -c1-250; wait; }
run default
G2048_HUGE=0 run small
cmp -s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/player_default.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/player_small.out && echo "full player: same output file both ways" || echo "full player: the output files DIFFER"

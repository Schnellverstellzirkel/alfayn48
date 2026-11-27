#!/bin/bash
# gblk2.sh NET... (copy of gblk.sh with the planner value from GV) (networks agent 2026-11-21): block fine-tune play gate without --topen. Whole player at rung 4, luck_v22f, 1,000 games from pools/leaf_f94_16384.bin, seed 41, paired against f94; traces for the block share by band
cd /home/amipo/workspace/Glass-of-water/g2048
B=/mnt/steamlibrary/g2048math/bin/luck_v22f; P=/mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
[ -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gb_f94.out ] || runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 --value 55 -- env G2048_HUGE=0 PLAYER_BIN=$B bash runs/player.sh 1000 41 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gb_f94.out $P --trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gb_f94.tr --tracex > /dev/null 2>&1
for n in "$@"; do
  # screen (networks agent 2026-11-22 12:10, after blk1 fell to 28%): 200 games first, the same first 200 games as the full run;
  # the 1,000 run goes only when the screen wins at least the base's first 200 minus 8 points
  runs/qrun.sh net 2 12 --gpu 6800 --value ${GV:-55} -- env G2048_HUGE=0 G2048_NETSHARE=0 PLAYER_BIN=$B PLAYER_NET=/mnt/steamlibrary/g2048math/nets/${n}_f94.bin bash runs/player.sh 200 41 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gs_$n.out $P > /dev/null 2>&1
  bw=$(head -200 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gb_f94.out | awk '{s+=$1} END {print s}'); aw=$(awk '{s+=$1} END {print s}' /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gs_$n.out)
  echo "screen $n: $aw of 200 won against $bw for f94"
  [ "$aw" -ge $((bw - 16)) ] || { echo "screen $n: below the bar, no 1,000 run"; continue; }
  runs/qrun.sh net 2 12 --gpu 6800 --value ${GV:-55} -- env G2048_HUGE=0 G2048_NETSHARE=0 PLAYER_BIN=$B PLAYER_NET=/mnt/steamlibrary/g2048math/nets/${n}_f94.bin bash runs/player.sh 1000 41 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gb_$n.out $P --trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gb_$n.tr --tracex > /dev/null 2>&1
done

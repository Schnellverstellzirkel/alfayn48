#!/bin/bash
# networks agent 2026-11-22 21:50: card order by information. w6 (win tables from 30720, ready) first, then blk2c (own games, the block arm that fits A's plan result),
# then w6o (own-games win tables) when its CPU fit is done, then blk2a and blk2b last
cd /home/amipo/workspace/Glass-of-water/g2048
GV=57 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gblk2.sh w6
GV=56 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gblk2.sh blk2c
runs/qwait.sh $(cat /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/win1o.pid) > /dev/null 2>&1
[ -f /mnt/steamlibrary/g2048math/nets/w6o_f94.bin ] && GV=56 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gblk2.sh w6o
GV=52 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gblk2.sh blk2a blk2b

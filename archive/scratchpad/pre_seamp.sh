#!/bin/bash
# pre_seamp.sh (networks agent 2026-11-22): the other side of the arrival seam. f94 + 41,993.9 on tables 1 to 10 (no other offset),
# the same 1,991 pre_pool boards, seed 7, luck_v22f, as pre_f94 and pre_stg2. Read once at 1,991 games.
cd /home/amipo/workspace/Glass-of-water/g2048; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 2 12 --gpu 6800 --value 55 -- env G2048_HUGE=0 G2048_NETSHARE=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22f PLAYER_NET=/mnt/steamlibrary/g2048math/nets/seamp_f94.bin bash runs/player.sh 1991 7 $S/pre_seamp.out $S/pre_pool.bin --trace $S/pre_seamp.tr --tracex > $S/pre_seamp.txt 2>&1

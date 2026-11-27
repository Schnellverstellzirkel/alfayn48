#!/bin/bash
# xp/mx_pool.sh DEPTH SEED GAMES TAG POOL (networks agent 2026-11-24, coordinator's cross-play): macroxue with its tables (2048b.v7, the
# binary with MX_START; tuple tables mmapped from run/ as in play.sh) from the boards of POOL: game i starts from board i mod size with
# seed SEED + i. -R15 stops a game at 32768. Out: $S/xp/TAG.out (one "score .. max .." line per game), trace run/mx_dD_TAG.bin.
cd /mnt/steamlibrary/g2048math/macroxue/run || exit 1
export MX_START=$5 MX_NOSAVE=1 MX_RSS_GB=1.5
../bin/2048b.v7 -d$1 -R15 -i$3 -s 2 -t /mnt/steamlibrary/g2048math/macroxue/run/mx_d$1_$4.bin $2 2> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/xp/$4.err | grep -a "^score\|^game#" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/xp/$4.out

#!/bin/bash
# networks agent 2026-11-23 07:05: card check of the combined merge build (live src after data's two card patches) against live luck_v22g bytes. Nothing set, 30 games of entry_28672 seed 41, live player.conf frozen copy.
cd /home/amipo/workspace/Glass-of-water/g2048
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mc2; P28=/mnt/steamlibrary/g2048math/pools/entry_28672.bin
export PLAYER_CONF=$D/live.conf
env PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22g bash runs/player.sh 30 41 $D/ref.out $P28 > $D/ref.log 2>&1
env PLAYER_BIN=$D/luck_merge2 bash runs/player.sh 30 41 $D/new.out $P28 > $D/new.log 2>&1
wc -l $D/ref.out $D/new.out
cmp -s $D/ref.out $D/new.out && echo "MERGE CARD CHECK: same bytes as luck_v22g" || echo "MERGE CARD CHECK: DIFFERENT from luck_v22g"
grep -ci "flight" $D/new.log

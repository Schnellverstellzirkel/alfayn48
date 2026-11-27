#!/bin/bash
# G=5 all-fit leaf on self-solved W (coordinator 16:15): MINI_SELF W of every no-gap state (MINI_SELFDUMP), the n-tuple fitted on all
# of them, then the same read as before (2-ply, prune 0.99, exact kept values, leaf below the cut); files deleted after.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; L=/mnt/steamlibrary/g2048math/netpd
P5=""; for c in 7 6 5 4; do P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
B="RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=$L/row1_g4_w.bin MINI_PLAY=0"
runs/qrun.sh net 1 6 --est 3600 -- env $B MINI_SELF=1 MINI_SELFDUMP=$L/g5_w.dump MINI_PLY=1 $S/pd/minitail_net 4 5 1 $P5 > $S/pd/wself_g5.txt 2>&1
[ -s $L/g5_w.dump ] || exit 1
runs/qrun.sh net 2 4 --est 1500 -- env LF_SPLIT=all LF_TUPLES=r6 $S/pd/leaffit3 $L/g5_w.dump $L/leaf_wall.f32 3 > $S/pd/leaf_r6_wall.txt 2>&1
rm -f $L/g5_w.dump; grep -q wrote $S/pd/leaf_r6_wall.txt || exit 1
runs/qrun.sh net 1 5 --est 1500 -- env $B MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=0.99 MINI_LEAF=$L/leaf_wall.f32 $S/pd/minitail_nan 4 5 1 $P5 > $S/pd/leafplay_r6_wall.txt 2>&1
rm -f $L/leaf_wall.f32 $L/row1_g4_w.bin

#!/bin/bash
# G=5 leaf, deciding arms: (a) fit on all no-gap states, (b) kept fit with the leaf only within 2 steps of a kept state
# (NaN elsewhere = bag). Both played 2-ply prune 0.99; dump, leaves and the row1_g4 copy deleted after.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=/mnt/steamlibrary/g2048math/netpd; T=/mnt/steamlibrary/g2048math/tgt_net/release
cp $T/leaffit $S/pd/leaffit3; cp $T/minitail $S/pd/minitail_nan
P5=""; for c in 7 6 5 4; do P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
runs/qrun.sh net 2 4 --est 1500 -- env LF_SPLIT=all LF_TUPLES=r6 $S/pd/leaffit3 $D/g5.dump $D/leaf_all.f32 3 > $S/pd/leaf_r6_all.txt 2>&1 &
runs/qrun.sh net 2 4 --est 900 -- env LF_SPLIT=kept LF_TUPLES=r6 LF_NEAR=2 $S/pd/leaffit3 $D/g5.dump $D/leaf_near2.f32 8 > $S/pd/leaf_r6_near2.txt 2>&1 &
wait; rm -f $D/g5.dump
for k in all near2; do grep -q wrote $S/pd/leaf_r6_$k.txt && runs/qrun.sh net 1 5 --est 1200 -- env RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=$D/row1_g4.bin MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=0.99 MINI_LEAF=$D/leaf_$k.f32 $S/pd/minitail_nan 4 5 1 $P5 > $S/pd/leafplay_r6_$k.txt 2>&1 & done
wait; rm -f $D/leaf_all.f32 $D/leaf_near2.f32 $D/row1_g4.bin

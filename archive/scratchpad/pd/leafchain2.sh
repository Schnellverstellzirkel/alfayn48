#!/bin/bash
# G=5 leaf arm, 'all' split: remake the dump, fit on every no-gap state, remake row1_g4 if gone, play 2-ply prune 0.99, delete all.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=/mnt/steamlibrary/g2048math/netpd; MT=/mnt/steamlibrary/g2048math/tgt_lean/release/minitail
P5=""; for c in 7 6 5 4; do P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done; P4=""; for c in 7 6 5 4; do P4="$P4 0:8,1:7,2:6,3:5,$c:4"; done
runs/qrun.sh net 1 4 --est 1800 -- env RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_DUMP=$D/g5.dump $MT 4 5 1 $P5 > $S/pd/g5dump2.txt 2>&1
[ -s $D/g5.dump ] || exit 1
runs/qrun.sh net 2 4 --est 5400 -- env LF_SPLIT=all LF_TUPLES=r6 $S/pd/leaffit $D/g5.dump $D/leaf_r6_all.f32 3 > $S/pd/leaf_r6_all.txt 2>&1
rm -f $D/g5.dump; grep -q wrote $S/pd/leaf_r6_all.txt || exit 1
SR=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin; MINE=0
if [ ! -s $SR ]; then SR=$D/row1_g4.bin; MINE=1; runs/qrun.sh net 1 2 --est 400 -- env RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_DUMP=$SR $MT 4 4 1 $P4 > $S/pd/g4dump.txt 2>&1; fi
runs/qrun.sh net 1 5 --est 1200 -- env RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=$SR MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=0.99 MINI_LEAF=$D/leaf_r6_all.f32 $MT 4 5 1 $P5 > $S/pd/leafplay_r6_all.txt 2>&1
rm -f $D/leaf_r6_all.f32; [ $MINE = 1 ] && rm -f $SR

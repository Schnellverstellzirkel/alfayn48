#!/bin/bash
# G=5 leaf arm: wait for the dump, fit the leaf (kept split), play 2-ply with the leaf below the 99% reach cut, delete the dump.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=/mnt/steamlibrary/g2048math/netpd
P5=""; for c in 7 6 5 4; do P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
while pgrep -f "MINI_DUMP=$D/g5.dump" >/dev/null || pgrep -f 'qrun.sh net 1 4 --est 1800' >/dev/null; do sleep 30; done
ls -la $D/g5.dump || exit 1
runs/qrun.sh net 2 4 --est 1800 -- env LF_SPLIT=kept LF_TUPLES=r6 $S/pd/leaffit $D/g5.dump $D/leaf_r6_kept.f32 8 > $S/pd/leaf_r6_kept.txt 2>&1
grep -q wrote $S/pd/leaf_r6_kept.txt || exit 1
runs/qrun.sh net 1 5 --est 3600 -- env RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=0.99 MINI_LEAF=$D/leaf_r6_kept.f32 /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P5 > $S/pd/leafplay_r6_kept.txt 2>&1

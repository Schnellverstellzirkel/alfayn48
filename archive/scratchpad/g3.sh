#!/bin/bash
# g3.sh (networks agent 2026-11-21): gate 3 of the TD(0) line. Whole player at rung 4 from the 400 held-out boards (5 games each, seed 7), f94 against the 12-table nets; td12_base must give the f94 bytes (TMAP wiring check)
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
B=$M/bin/luck_v22f
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_BIN=$B bash runs/player.sh 2000 7 $S/g3_f94.out $S/g3_pool.bin --trace $S/g3_f94.tr --tracex > /dev/null 2>&1
for n in base eta0.003 eta0.01; do
  [ -f $M/nets/td12_$n.bin ] || continue
  runs/qrun.sh net 2 12 --gpu 7100 -- env G2048_HUGE=0 PLAYER_BIN=$B PLAYER_CONF=$S/player_td.conf PLAYER_NET=$M/nets/td12_$n.bin bash runs/player.sh 2000 7 $S/g3_$n.out $S/g3_pool.bin --trace $S/g3_$n.tr --tracex > /dev/null 2>&1
done
md5sum $S/g3_*.out | cut -c1-12

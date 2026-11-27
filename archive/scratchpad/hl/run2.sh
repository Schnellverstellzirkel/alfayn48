#!/bin/bash
# run2.sh (networks agent 2026-11-23 08:25): run.sh with --oldbin (new card rule: both frozen arms use old binaries, luck_v22u and luck_v22g). Skips finished files.
# networks agent 2026-11-22 23:58: headline of g1h from an empty board. Paired: frozen player.conf with g1h (conf_g1h) against the
# frozen copy before it (conf_pre), seeds 35001-35016, 500 games each = 8,000 pairs, fixed before the start and read once at 8,000 with luckfit --pair
cd /home/amipo/workspace/Glass-of-water/g2048
for s in $(seq 35001 35016); do for a in pre g1h; do
  [ -s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/${a}_$s.out ] && [ $(wc -l < /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/${a}_$s.out) -eq 500 ] && continue
  runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 --oldbin --value 57 -- env G2048_HUGE=0 PLAYER_CONF=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/conf_$a.conf bash runs/player.sh 500 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/${a}_$s.out > /dev/null 2>&1
done; done
echo "headline done $(date +%H:%M)"

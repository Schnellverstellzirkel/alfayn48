#!/bin/bash
# whole-player pairs in leftover flight slots: waits while /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/a_prio exists (line (a) runs first)
cd /home/amipo/workspace/Glass-of-water/g2048
until grep -q "rule seed 10:" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wpn_rule_10.txt 2>/dev/null; do sleep 30; done
for sd in 11 12 13 14 15 16 17 18 19 20; do
  [ -e /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pairstop ] && exit 0
  while [ -e /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/a_prio ]; do sleep 30; done
  [ -e /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wpn_base_$sd.txt ] || nohup bash -c "runs/qrun.sh net 3 10 --membound --shared f94:6 -- env PLAYER_DROP=rule G2048_TTBITS=14 G2048_LCBITS=16 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wpn.sh base $sd 1000 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin --fold > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wpn_base_$sd.txt 2>&1" > /dev/null 2>&1 &
  FQGB=10 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/fq2.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wpn_rule_$sd.txt bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wpn.sh rule $sd 1000 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin
done

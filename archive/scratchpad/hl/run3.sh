#!/bin/bash
# run3.sh (networks agent 2026-11-23 16:17, coordinator): g1h is out of player.conf, so the headline needs only the pre arm (the live
# player now). run2.sh stopped after it queued pre_35015; this waits for that job, then runs the pre arm to seed 35016. Same settings as run2.sh.
cd /home/amipo/workspace/Glass-of-water/g2048
while kill -0 3056996 2>/dev/null; do sleep 30; done
for s in $(seq 35001 35016); do a=pre
  [ -s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/${a}_$s.out ] && [ $(wc -l < /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/${a}_$s.out) -eq 500 ] && continue
  runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 --oldbin --value 57 -- env G2048_HUGE=0 PLAYER_CONF=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/conf_$a.conf bash runs/player.sh 500 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl/${a}_$s.out > /dev/null 2>&1
done
echo "headline done $(date +%H:%M)"

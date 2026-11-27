#!/bin/bash
# stopdseed.sh (architecture agent 2026-11-27 13:56, coordinator): stop the v43dseed job at the next chunk boundary (the first new "v43dseed: chunk"
# line), to free memory for Lean's ring dry start; the finished chunks stay in v43dseed/.
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv
n0=$(grep -c "^v43dseed: chunk" $A/v43dseed.txt); while [ $(grep -c "^v43dseed: chunk" $A/v43dseed.txt) -le $n0 ] && pgrep -f v43dseed.sh > /dev/null; do sleep 2; done
cd /home/amipo/workspace/Glass-of-water/g2048; python3 runs/q.py cancel speed_1127_134912_3455444; echo "stopdseed: stopped at $(date +%H:%M:%S) after: $(grep '^v43dseed: chunk' $A/v43dseed.txt | tail -1 | cut -c1-120)"

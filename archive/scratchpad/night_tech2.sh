#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
python3 runs/rails_race.py --base "--v 13 --ahead 3 --no4 2 --w11 0 --margin 1000" --max 6000 --seed 1000 -- "--wst 0" "--wst 0.35" "--wst 0.7" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/race_wst4.out 2>&1
python3 runs/rails_tune.py --sweeps 3 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tune.out 2>&1

#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
python3 runs/rails_race.py --max 8000 --seed 900 -- "--wst 0.25" "--wst 0.5" "--wst 1" "--wst 2" "--wst 4" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/race_wst.out 2>&1
python3 runs/rails_race.py --base "--v 13 --ahead 3 --no4 2 --w11 0 --margin 1000" --max 4000 --seed 950 -- "--wst 0.5" "--wst 1" "--wst 2" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/race_wst3.out 2>&1
python3 runs/rails_tune.py --sweeps 3 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tune.out 2>&1

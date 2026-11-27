#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
python3 runs/rails_race.py --base "--v 30 --ahead 3 --no4 2 --msmooth 300" --max 3000 --seed 1800 -- "--msmooth 600" "--msmooth 1000" "--msmooth 2000" "--msmooth 4000" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/race_smooth2.out 2>&1
python3 runs/rails_tune.py --base "--v 30 --ahead 3 --no4 2" --weights "--mempty 270 --mmerge 700 --mmono 47 --msum 11 --msmooth 600" --games 2000 --sweeps 2 --seed 9800 --log runs/rails_tune30.log > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tune30.out 2>&1

#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
python3 runs/rails_race.py --base "--v 13 --ahead 3 --no4 2 --w11 0 --margin 1000 --wpair 0.3333" --max 6000 --seed 1500 -- "--par 1" "--par 2" "--par 1 --w8 0" "--par 2 --w8 0.5" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/race_par.out 2>&1
target/release/rails 2000 1400 --v 13 --ahead 6 --no4 2 --w11 0 --margin 1000 --wpair 0.3333 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ahead6.out 2>&1
python3 runs/rails_tune.py --sweeps 3 --seed 9500 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tune.out 2>&1

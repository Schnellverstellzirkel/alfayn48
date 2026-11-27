#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
python3 runs/rails_race.py --base "--v 30 --ahead 3 --no4 2" --max 3000 --seed 1700 -- "--msmooth 30" "--msmooth 100" "--msmooth 300" "--mstep 50" "--mstep 200" > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/race_smooth.out 2>&1
python3 runs/rails_tune.py --base "--v 30 --ahead 3 --no4 2" --weights "--mempty 270 --mmerge 700 --mmono 47 --msum 11" --games 2000 --sweeps 2 --seed 9800 --log runs/rails_tune30.log > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tune30.out 2>&1
r=$(target/release/rails 1000 1602 --v 30 --ahead 5 --no4 2 2>&1 | grep -E "reach  2048|reach  4096|reach  8192|reach 16384|reach 32768|mean length" | tr -s ' ' | tr '\n' ' '); echo "[1000 1602 --ahead 5 --no4 2] $r" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v30.out

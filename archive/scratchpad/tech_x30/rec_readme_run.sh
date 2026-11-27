#!/bin/bash
# record standalone from an empty board at the settings its help documents for AI testing (python -m backend.ai_batch defaults:
# 4 threads a game, time ratio 2.1, spawn 4 at 0.1): search + built-in L3, no downloaded tables. 2 games side by side, 250 each
# (500), seed 6202. Results rerd_$w.out (k won sum steps L3moves secs), traces in our cell order.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30
cd $S/recapp; export PYTHONPATH=$S/recstub OMP_NUM_THREADS=4
for w in 0 1; do python3 $S/rec_empty.py - $((w*250)) $((w*250+250)) $S/rerd_$w.out 2.1 4 6202 > $S/rerd_$w.log 2>&1 & done; wait

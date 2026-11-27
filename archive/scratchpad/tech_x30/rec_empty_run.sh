#!/bin/bash
# record standalone from an empty board (coordinator 2026-11-23, stage budget as Lean 9.89): 4 single-thread games side by side,
# 125 each (500), time ratio 1.0, traces in our cell order. Results reree_$w.out (k won sum steps L3moves secs).
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/recapp; export PYTHONPATH=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/recstub OMP_NUM_THREADS=1
for w in 0 1 2 3; do python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/rec_empty.py - $((w*125)) $((w*125+125)) /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/reree_$w.out 1.0 1 6101 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/reree_$w.log 2>&1 & done; wait

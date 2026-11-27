#!/bin/bash
# data agent 2026-11-26 03:40: cascade guard for iteration I (arg): the home-guarded exact leaf, the evaluation with it (leaf H), and the
# guard (f12pi_guard.py) when the plain exact-leaf evaluation (leaf B, f12pi_EB2_I.txt) has finished.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
echo "=== home-guarded exact leaf"; bash $S/f12exact_home.sh $1
echo "=== leaf H"; bash $S/f12pi_PH.sh $1 H
if [ $(grep -c "certified overrides" $S/f12pi_EB2_$1.txt 2>/dev/null) -ge 2 ]; then echo "=== guard"; python3 $S/f12pi_guard.py $1; else echo "leaf B not finished: run f12pi_guard.py $1 later"; fi

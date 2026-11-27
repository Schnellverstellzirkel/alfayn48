#!/bin/bash
# data agent 2026-11-26 03:35: one full free12 policy-iteration step I with the cascade guard (arg: I): pass A on all live moves so far
# (next batch, stop boards), the plain exact leaf (--dup 11), the evaluations with the layout leaf (A) and the exact leaf (B), the
# home-guarded exact leaf and its evaluation (H), then the guard and the guarded store itIB_certg.bin.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
echo "=== pass A"; bash $S/f12pi_A.sh $1
echo "=== exact leaf"; bash $S/f12exact.sh $1
echo "=== leaf A (layout)"; bash $S/f12pi_P.sh $1 A
echo "=== leaf B (exact)"; bash $S/f12pi_P.sh $1 B
echo "=== home-guarded exact leaf"; bash $S/f12exact_home.sh $1
echo "=== leaf H"; bash $S/f12pi_PH.sh $1 H
echo "=== guard"; python3 $S/f12pi_guard.py $1

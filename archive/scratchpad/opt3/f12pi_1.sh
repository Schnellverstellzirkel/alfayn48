#!/bin/bash
# data agent 2026-11-26 00:00: iteration 1 of the free12 policy iteration in one job: pass A (layout leaf, stop boards, next batch),
# the exact last-stage solve probing the stop boards (plus the rung-4 arrivals and pl_31744 as the leaf check), then pass B (exact leaf).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
echo "=== pass A"; bash $S/f12pi_A.sh 1
echo "=== exact leaf"; bash $S/f12exact.sh 1
echo "=== pass B"; bash $S/f12pi_B.sh 1

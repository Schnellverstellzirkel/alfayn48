#!/bin/bash
# data agent 2026-11-26 01:20: iteration I (arg): exact last-stage solve probing pass A's stop boards (plus the leaf check), then the
# policy evaluation with the layout leaf (A) and with the exact leaf (B), both with the reach in the gain dump.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
echo "=== exact leaf"; bash $S/f12exact.sh $1
echo "=== leaf A (layout)"; bash $S/f12pi_P.sh $1 A
echo "=== leaf B (exact)"; bash $S/f12pi_P.sh $1 B

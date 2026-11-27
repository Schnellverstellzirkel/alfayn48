#!/bin/bash
# data agent 2026-11-26 01:35: one full free12 policy-iteration step I (arg): pass A on all live moves so far (live.bin rebuilt, stop
# boards, next batch poolI_NNN.bin), the exact last-stage solve probing the stop boards, then the evaluations with the layout leaf (A)
# and the exact leaf (B) with the reach-weighted sums and the override stores.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
echo "=== pass A"; bash $S/f12pi_A.sh $1
echo "=== exact leaf"; bash $S/f12exact.sh $1
echo "=== leaf A (layout)"; bash $S/f12pi_P.sh $1 A
echo "=== leaf B (exact)"; bash $S/f12pi_P.sh $1 B

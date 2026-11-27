#!/bin/bash
# data agent 2026-11-26 01:05: iteration I (arg): the exact last-stage solve probing pass A's stop boards (and the leaf check), then pass B.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
echo "=== exact leaf"; bash $S/f12exact.sh $1
echo "=== pass B"; bash $S/f12pi_B.sh $1

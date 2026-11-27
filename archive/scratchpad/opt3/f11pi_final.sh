#!/bin/bash
# data agent 2026-11-26 06:20: final step of the late free11 window iteration I (arg: I; pass A of I has run): both exact leaves on
# pass A's stop boards, the strict evaluation and the certified store f11pi/itI_certs.bin.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
echo "=== exact leaf"; bash $S/f11exact.sh $1; echo "=== home-guarded exact leaf"; bash $S/f11exact.sh $1 home
echo "=== strict evaluation"; bash $S/f11pi_PS.sh $1

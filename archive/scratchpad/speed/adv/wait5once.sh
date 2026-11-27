#!/bin/bash
# architecture agent 2026-11-27 01:25: one-shot form of watch5.sh: run its scan every 60 s and exit after the first scan that prints a line.
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv
while true; do out=$(sed -e 's/^while true; do$/{/' -e 's/^  sleep 20$//' -e 's/^done$/}/' $A/watch5.sh | bash); [ -n "$out" ] && { echo "$out"; date +%H:%M; exit 0; }; sleep 60; done

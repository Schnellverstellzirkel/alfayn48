#!/bin/bash
# a luck that is stopped after 20 s (architecture agent 2026-11-24: many client starts in a row, to catch the start-up failure)
exec timeout 20 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/luck_cs2 "$@"

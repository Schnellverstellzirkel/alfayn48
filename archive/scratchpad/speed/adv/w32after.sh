#!/bin/bash
# architecture agent 2026-11-27 01:28: start data's batch 0 (w32b0.sh) only after bl5chk passes: a "bl5chk: 2092 boards:" line with no "differ" and
# no "no line" entry (MOVE 9 is allowed: blpi5 retries it). A failed check stops here and nothing is queued.
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv
until grep -q "^bl5chk: [0-9]* boards:" $A/bl5chk.txt 2>/dev/null; do sleep 60; done
l=$(grep "^bl5chk: [0-9]* boards:" $A/bl5chk.txt); echo "w32after: $l ($(date +%H:%M))"
echo "$l" | grep -qE "differ|no line" && { echo "w32after: bl5chk not clean, batch 0 not started"; exit 3; }
bash $A/w32b0.sh

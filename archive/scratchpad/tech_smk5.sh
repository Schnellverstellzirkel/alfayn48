#!/bin/bash
for m in 5 20 60; do /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_run.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_luck4 smk_tp$m 48 7 --tprep 128:640:$m | grep -h "tprep\|plain"; done

#!/bin/bash
J=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump
for jp in 0 0.1 0.2; do $J/runj_all.sh a_$jp $jp $J/all/fw_all.bin; done

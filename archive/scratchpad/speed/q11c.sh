#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
F="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/real1x4.ltab --lstages 11,12,13 --ahead 3 --no4 2"
for B in rails_v11_10 rails_v11 rails_v11_14; do /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/mx.sh "v31 4 stages, board table" 12 "$F" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/$B; done

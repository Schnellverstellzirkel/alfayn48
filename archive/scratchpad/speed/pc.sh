#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
./rails_pc 2 9 --v 13 --ahead 3 --no4 2 --w11 0 --margin 1000 --prunecount 2>&1 >/dev/null | grep -A6 prunecount | cut -c1-230
./rails_pc 1 9 --v 13 --ahead 5 --no4 2 --w11 0 --margin 1000 --prunecount 2>&1 >/dev/null | grep -A6 prunecount | cut -c1-230

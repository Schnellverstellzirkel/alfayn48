#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
runs/speed_check.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_ref3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_spec9 24
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for A in "--ahead 3" "--ahead 4 --no4 2" "--ahead 3 --soft 1"; do for b in rails_ref3 rails_spec9 rails_ref3 rails_spec9; do
/usr/bin/time -f "$b [$A]: %e s wall, %U s user" ./$b 24 9 --v 13 $A --w11 0 --margin 1000 > /dev/null; done; done

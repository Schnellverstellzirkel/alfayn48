#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for A in "--ahead 3 --no4 2 --soft 1" "--ahead 5 --no4 2 --soft 1" "--ahead 3 --soft 0.5"; do for b in rails_ref6 rails_soft; do
perf stat -e instructions:u -x, -o softab.stat ./$b 6 9 --v 13 $A --w11 0 --margin 1000 > softab_$b.out 2>&1; echo "$A $b $(cut -d, -f1 softab.stat | tail -1) $(cmp -s softab_rails_ref6.out softab_$b.out && echo SAME || echo DIFF)"; done; done

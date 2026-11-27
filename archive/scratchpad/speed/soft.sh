#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for A in "" "--soft 1"; do perf stat -e instructions:u,cycles:u -x, -o soft.stat ./${B:-rails_ref2} 6 9 --v 13 --ahead 3 --w11 0 --margin 1000 $A > soft_${B:-rails_ref2}_${A// /_}.out 2>&1; echo "${B:-rails_ref2} [$A] $(cut -d, -f1 soft.stat | tail -2 | tr '\n' ' ') moves $(grep 'mean length' soft_${B:-rails_ref2}_${A// /_}.out | sed 's/.*mean length//')"; done

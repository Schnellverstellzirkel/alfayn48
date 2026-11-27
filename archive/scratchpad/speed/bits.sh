#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for A in "--ahead 5" "--ahead 4" "--ahead 3"; do for b in rails_b12 rails_b14 rails_b16; do
perf stat -e instructions:u,cycles:u -x, -o bits.stat ./$b ${G:-6} 9 --v 13 $A --no4 2 --w11 0 --margin 1000 > bits_$b.out 2>&1; echo "$A --no4 2 $b $(cut -d, -f1 bits.stat | tail -2 | tr '\n' ' ') $(cmp -s bits_rails_b12.out bits_$b.out && echo SAME || echo DIFF)"; done; done

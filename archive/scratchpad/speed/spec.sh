#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for A in "--ahead 3" "--ahead 3 --nospec" "--ahead 4 --no4 2"; do for b in rails_ref3 rails_spec; do [ "$b$A" = "rails_ref3--ahead 3 --nospec" ] && continue
perf stat -e instructions:u -x, -o spec.stat ./$b 6 9 --v 13 $A --w11 0 --margin 1000 > spec_$b.out 2>&1; echo "$A $b $(cut -d, -f1 spec.stat | tail -1) $(cmp -s spec_rails_ref3.out spec_$b.out && echo SAME || echo DIFF)"; done; done

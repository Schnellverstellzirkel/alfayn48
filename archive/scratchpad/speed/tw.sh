#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for A in "--ahead 3" "--ahead 4 --no4 2" "--ahead 2"; do
for b in rails_ref2 rails_2w11 rails_2w12; do perf stat -e instructions:u -x, -o tw.stat ./$b 6 9 --v 13 $A --w11 0 --margin 1000 > tw_$b.out 2>&1; echo "$A $b $(cut -d, -f1 tw.stat | tail -1) $(cmp -s tw_rails_ref2.out tw_$b.out && echo SAME || echo DIFF)"; done; done
./cnt_2w11 6 9 --v 13 --ahead 3 --w11 0 --margin 1000 2>&1 >/dev/null | tail -1
./cnt_2w12 6 9 --v 13 --ahead 3 --w11 0 --margin 1000 2>&1 >/dev/null | tail -1

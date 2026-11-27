#!/bin/bash
# tech A's board bcde789a44631210 under the frozen-row model: rows 0 and 1 free, row 2 = 1024 512 256 128 fixed, the goal a second 128 next to the fixed 128
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/rowend; B=/mnt/steamlibrary/g2048math/tgt_lean/release/minitail
for W in 0 0.5 1; do echo "== W $W"; MINI_Q=$O/q.txt $B 3 7 $W 8:10,9:9,10:8,11:7 2>&1 | grep -v "^  placement"; done
echo "== W 0, the goal only on r1c3 (cell 7)"; MINI_GOALCELL=7 MINI_Q=$O/q.txt $B 3 7 0 8:10,9:9,10:8,11:7 2>&1 | grep -v "^  placement"

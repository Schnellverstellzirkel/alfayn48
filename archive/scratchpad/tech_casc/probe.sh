#!/bin/bash
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_casc; E=/home/amipo/workspace/Glass-of-water/g2048/target/release/endsolve
for b in $(grep loss $D/entries.txt | head -2 | awk '{print $4}'); do
  for sm in 32784 32800; do echo "== $b smax $sm"; /usr/bin/time -f "%e s %M KB" $E board $b 500000000 4 $sm 0 2>&1 | grep -v "^fwd\|^bwd"; done
done

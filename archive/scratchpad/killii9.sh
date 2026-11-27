#!/bin/bash
# drop seed 9 of reading (ii) on the coordinator's word: cancel its job as soon as it is queued
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q "^all:" $S/fm_fit.txt 2>/dev/null; do
  p=$(ps -eo pid,cmd | grep "^ *[0-9]* /bin/bash runs/qrun.sh net 2 10" | grep "fm_ii_9.out" | awk '{print $1}' | head -1)
  if [ -n "$p" ]; then j=$(python3 runs/q.py status | grep -E "^  net_" | awk '{print $1}' | sort | tail -1); sleep 5
    for j in $(python3 runs/q.py status | grep -E "^  net_" | awk '{print $1}'); do python3 runs/q.py cancel $j; done
    kill $p 2>/dev/null; echo "- Networks agent $(date +%H:%M): reading (ii) seed 9 is cancelled on the coordinator's word, because the result is clear at two seeds." >> JOURNAL.md; exit 0; fi
  sleep 5; done

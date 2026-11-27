#!/bin/bash
# wait for chunk 0 of open.sh (off0 and on0 done), stop open.sh and its player by PID, then queue blk2.sh
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_open
until grep -q "plain count" $D/on0.txt 2>/dev/null; do sleep 30; kill -0 3609937 2>/dev/null || break; done
kill 3609937 2>/dev/null; sleep 2
for p in $(ps -eo pid,args | grep "tech_luck_open" | grep -v grep | grep "/tech_open/off1\|/tech_open/on1\|pc1.bin" | awk '{print $1}'); do kill $p; done
sleep 5; ps -eo pid,args | grep tech_luck_open | grep -v grep | cut -c1-120
echo "chunk 0 stopped at $(date +%H:%M)"

#!/bin/bash
# wait for a new journal line "GPU free until HH:MM", then run gap25.sh until the earliest end among the new lines
cd /home/amipo/workspace/Glass-of-water/g2048; P='GPU free until [0-9][0-9]:[0-9][0-9]'; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
grep "$P" JOURNAL.md | sort > $N/slots_old.txt
until [ -n "$(grep "$P" JOURNAL.md | sort | comm -13 $N/slots_old.txt -)" ]; do sleep 15; done
sleep 20; E=$(grep "$P" JOURNAL.md | sort | comm -13 $N/slots_old.txt - | grep -o "$P" | grep -o "[0-9][0-9]:[0-9][0-9]$" | sort | head -1 | tr -d :)00
echo "gap until $E, seen at $(date +%H:%M:%S)"
runs/qrun.sh speed 2 13 --gpu 6800 --shared f94:6 -- $N/gap25.sh $E > $N/gap25.qlog 2>&1
echo "ended $(date +%H:%M:%S)"

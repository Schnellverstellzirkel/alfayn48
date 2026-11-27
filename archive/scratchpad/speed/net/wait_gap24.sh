#!/bin/bash
# wait for a line "GPU free until HH:MM" with a real time, then run gap24.sh inside it
cd /home/amipo/workspace/Glass-of-water/g2048; P='GPU free until [0-9][0-9]:[0-9][0-9]'
n0=$(grep -c "$P" JOURNAL.md)
until [ "$(grep -c "$P" JOURNAL.md)" -gt "$n0" ]; do sleep 15; done
E=$(grep -o "$P" JOURNAL.md | tail -1 | grep -o "[0-9][0-9]:[0-9][0-9]$" | tr -d :)00
echo "gap until $E, seen at $(date +%H:%M:%S)"
runs/qrun.sh speed 2 13 --gpu 6800 --shared f94:6 -- /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/gap24.sh $E > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/gap24.qlog 2>&1
echo "ended $(date +%H:%M:%S)"

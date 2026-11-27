#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; n0=$(grep -c "GPU free until" JOURNAL.md)
until [ "$(grep -c 'GPU free until' JOURNAL.md)" -gt "$n0" ]; do sleep 15; done
L=$(grep "GPU free until" JOURNAL.md | tail -1); E=$(echo "$L" | grep -o "GPU free until [0-9][0-9]:[0-9][0-9]" | grep -o "[0-9][0-9]:[0-9][0-9]" | tr -d :)00
echo "gap: $(echo $L | cut -c1-70) -> end $E, at $(date +%H:%M:%S)"
runs/qrun.sh speed 2 8 --gpu 6800 --shared f94:6 -- /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/gap4.sh $E > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/gap4.qlog 2>&1
echo "ended $(date +%H:%M:%S)"

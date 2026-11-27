#!/bin/bash
# B must not be starved: if A's 12 GB solve has ended while a flight job of mine is still queued, cancel that queued job (its rule file too) until B's job runs
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
while true; do
  q=$(python3 runs/q.py status)
  echo "$q" | grep -E "^  tech" | grep -E "23 GB cap|2[0-9]\.[0-9] now" | grep -vq "done\|failed" && exit 0   # B runs
  if ! echo "$q" | grep -E "^  tech" | grep -v "done\|failed" | grep -q "12 GB"; then
    for j in $(echo "$q" | grep -E "^  net_[0-9_]+ +2 cores, 10 GB, gpu 6800" | awk '{print $1}'); do
      python3 runs/q.py cancel $j >/dev/null; echo "- Networks agent $(date +%H:%M): A's solve ended while my flight job $j was queued; cancelled it so B starts first." >> JOURNAL.md; done
  fi
  sleep 20
done

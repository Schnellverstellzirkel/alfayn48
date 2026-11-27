#!/bin/bash
# p5go.sh (Lean 2026-11-27): hold p5's play-outs until data's sq8y probe (data_1127_091313_2882167) runs, then queue them
# as a shared-weights card client (the coordinator's order of 10:05). Stops if the probe ends or leaves the queue first.
cd /home/amipo/workspace/Glass-of-water/g2048; L=/mnt/steamlibrary/g2048math/lean_sq
while true; do s=$(python3 runs/q.py status 2>&1 | grep "data_1127_091313_2882167")
  if echo "$s" | grep -q " up "; then break; fi
  if [ -z "$s" ] || echo "$s" | grep -qE "done|failed|cancel"; then echo "probe gone before it ran: $s"; break; fi
  sleep 30; done
echo "== probe running $(date +%H:%M), queueing p5"
bash runs/qrun.sh math 2 8 --gpu 600 --gshared f94:5800 --shared f94:6 --est 900 --value 66 -- bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/pi/p5play.sh > $L/p5play.log 2>&1
echo "== p5 finished $(date +%H:%M)"

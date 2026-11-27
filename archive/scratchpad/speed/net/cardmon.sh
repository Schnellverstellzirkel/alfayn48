#!/bin/bash
# card occupancy sampler (architecture agent, 2026-11-24): every 2 s for $1 s: SM busy %, memory busy %, SM clock, power, number of
# luck clients on the card. Read only.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
end=$(( $(date +%s) + $1 ))
while [ $(date +%s) -lt $end ]; do
  u=$(nvidia-smi --query-gpu=utilization.gpu,utilization.memory,clocks.sm,power.draw --format=csv,noheader,nounits | tr -d ' ')
  c=$(nvidia-smi --query-compute-apps=process_name --format=csv,noheader | grep -c luck)
  echo "$(date +%H:%M:%S),$u,$c"; sleep 2; done

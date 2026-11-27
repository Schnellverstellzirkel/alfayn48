#!/bin/bash
# union math_1124_162718 (pid 3567219): anon RSS, MemAvailable, card % and card processes every 20 s to 01:00 (second log from 19:36)
O=$1; P=3567219; : >> $O
E=$(date -d "2026-11-25 01:00" +%s); while [ $(date +%s) -lt $E ] && [ -d /proc/$P ]; do
  echo "$(date +%H:%M:%S) $(awk '/RssAnon/{printf "%.2f", $2/1048576}' /proc/$P/status) $(awk '/MemAvailable/{printf "%.1f", $2/1048576}' /proc/meminfo) $(nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) $(nvidia-smi --query-compute-apps=pid --format=csv,noheader | wc -l)" >> $O; sleep 20; done

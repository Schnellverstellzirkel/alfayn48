#!/bin/bash
# thr.sh: every 2 s, the number of threads of the running flight that used CPU and their ticks, while gap22 runs
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/thr.log
declare -A prev
while pgrep -f gap22.sh >/dev/null; do
  P=$(for p in $(pgrep -f "target_speed/release/luck"); do [ "$(cat /proc/$p/comm 2>/dev/null)" = luck ] && echo $p; done | head -1)
  if [ -n "$P" ]; then line="$(date +%T) pid $P:"; for t in /proc/$P/task/*; do id=${t##*/}; v=$(cut -d' ' -f14 $t/stat 2>/dev/null); [ -z "$v" ] && continue; k="$P.$id"; d=$(( v - ${prev[$k]:-$v} )); prev[$k]=$v; [ $d -gt 5 ] && line="$line $d"; done; echo "$line" >> $O; fi
  sleep 2; done

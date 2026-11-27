#!/bin/bash
# architecture agent 2026-11-27 05:20: one-shot waiter for the next stack5 seed read. Each try of the old pairretry truncates its stack5_N.txt
# (tee /dev/stderr reopens the file), so line counts cannot be kept: grep the whole file for the result line, once per seed (mon/rep_N).
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv
while true; do
  for s in 1 2 3 4 5; do [ -f $A/mon/rep_$s ] && continue
    l=$(grep -h "^pairtest stack5_empty_$s: 4000 of 4000" $A/stack5_$s.txt 2>/dev/null | tail -1)
    [ -n "$l" ] && { touch $A/mon/rep_$s; echo "$l" | cut -c1-260; date +%H:%M; exit 0; }; done
  [ -s $A/stk5sup.txt ] && [ ! -f $A/mon/sup_seen_$(wc -l < $A/stk5sup.txt) ] && { touch $A/mon/sup_seen_$(wc -l < $A/stk5sup.txt); tail -2 $A/stk5sup.txt; exit 0; }
  sleep 60; done

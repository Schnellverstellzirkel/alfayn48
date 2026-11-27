#!/bin/bash
# architecture agent 06:25: one-shot waiter for events worth a report: a seed read, a rescue or chk5 result, a new rescuewatch line,
# the clean pool (clean45.txt), the five-seed pools (stk5sup2), f12rep3's result. Each event is marked once in mon/.
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv
ev() { [ -f $A/mon/$1 ] && return 1; touch $A/mon/$1; return 0; }
while true; do
  for s in 1 2 3 4 5; do l=$(grep -h "^pairtest stack5_empty_$s: 4000 of 4000" $A/stack5_$s.txt 2>/dev/null | tail -1)
    [ -n "$l" ] && ev rep_$s && { echo "$l" | cut -c1-260; date +%H:%M; exit 0; }; done
  for f in $A/rescue/s*_c*.txt $A/rescue/chk_*.txt; do [ -f "$f" ] || continue; l=$(grep -h "^rescue:\|^chk5:" $f | tail -1)
    [ -n "$l" ] && ev res_$(basename $f .txt) && { echo "$l"; date +%H:%M; exit 0; }; done
  n=$(wc -l < $A/rescuewatch.txt 2>/dev/null || echo 0); [ "$n" -gt 0 ] && ev rw_$n && { tail -1 $A/rescuewatch.txt; exit 0; }
  grep -q "clean" $A/clean45.txt 2>/dev/null && ev clean45 && { tail -5 $A/clean45.txt | cut -c1-260; date +%H:%M; exit 0; }
  grep -q "all five seeds have read" $A/stk5sup.txt && ev all5 && { sleep 120; tail -9 $A/stk5sup.txt | cut -c1-260; exit 0; }
  [ -s $A/f12rep3.txt ] && grep -qE "^pairtest .*: [0-9]+ of|failed" $A/f12rep3.txt && ev f12rep3 && { tail -3 $A/f12rep3.txt | cut -c1-260; exit 0; }
  sleep 60; done

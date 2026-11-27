#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/home/amipo/workspace/Glass-of-water/g2048/target_opt
while pgrep -f "$S/q7.sh" >/dev/null; do sleep 2; done
EV=cycles:u,instructions:u,cache-misses:u,ls_l1_d_tlb_miss.all:u,dTLB-load-misses:u
echo "### W1, V0: huge pages requested against not requested, alternating"; date; free -g | head -2
for r in 1 2 3 4; do $S/meas.sh $T/v0/release ab$r.hp w1 $EV | grep -v '^luck'; G2048_HUGE=0 $S/meas.sh $T/v0/release ab$r.nh w1 $EV | grep -v '^luck'; done
date; echo "### q8 done"

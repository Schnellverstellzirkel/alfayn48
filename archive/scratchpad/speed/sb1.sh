#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; B=lines,squares,L,T,S; P="$B;$B;$B;$B"
for X in "" ",P5" ",R6" ",P5,L5" ",R6,A6" ",R6,A6,Z6"; do
  perf stat -e task-clock,L1-dcache-load-misses,dTLB-load-misses,cache-misses -x, -o /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/sb.perf /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/shapebench1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/layout_big.txt "$P$X" --stages 11,12,13 --roots 400 --ahead 3 | cut -c1-200
  awk -F, '/L1-dcache|dTLB|cache-misses/{printf "    %s %.3e |", $3, $1} END {print ""}' /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/sb.perf
done

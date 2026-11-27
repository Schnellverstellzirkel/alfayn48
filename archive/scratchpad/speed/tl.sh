#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
R5="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/five4.ltab --lshapes lines,squares,L,T,S --lstages 11,12,13"
for E in 16 13 0; do /usr/bin/time -f "%U CPU s" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_lhand1 8 9 $R5 --ahead 3 --no4 2 --lhand $E 2>&1 | grep -a "mean length\|reach  8192\|reach 16384\|CPU s" | tr '\n' '|'; echo " <- --lhand $E"; done

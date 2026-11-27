#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; export RAYON_NUM_THREADS=1; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp
A="0 91 --shapes lines,squares,L,T,S --stages 11,12,13 --big L5@3,P5@3 --load /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/g_big_r1.bin --eval 4 --ahead 2 --evalsums"
/usr/bin/time -f "%U CPU s" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/td_ref7 $T/tb0.bin $A 2>&1 | grep -a "eval\|CPU s\|panic" | cut -c1-200
/usr/bin/time -f "%U CPU s" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/td_big1 $T/tb1.bin $A 2>&1 | grep -a "eval\|CPU s\|panic" | cut -c1-200
G2048_BANDCHECK=1 /usr/bin/time -f "%U CPU s (every value compared with the plain reading)" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/td_big1 $T/tb2.bin $A 2>&1 | grep -a "eval\|CPU s\|panic" | cut -c1-200

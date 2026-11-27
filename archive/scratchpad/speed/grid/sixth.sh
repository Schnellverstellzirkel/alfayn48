#!/bin/bash
# a second seed of 200 boards on the forty-stage table for the plain arm and schedule A
cd /home/amipo/workspace/Glass-of-water/g2048; export BE=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE40.txt TAB=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e40_f.bin
ST="s24576:1 s28672:2 s30720:2 s31744:1 e15:2"; PO="--poolmin 14 --poolmax 14"; CA="--carries 16384,20480,24576,28672,30720,31744,32256 --nearlo 0.125 --nearhi 0.25"
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/armz.sh q40s2 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/rails_sched3 200 1077 "$ST" "$PO" "6_1e-2=--ahead 6 --pcut 1e-2" "schedA=--ahead 6 --pcut 1e-2 $CA --midahead 6 --midpcut 3e-2"

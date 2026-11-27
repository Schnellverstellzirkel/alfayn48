#!/bin/bash
# short runs (each under 1 minute) of the G = 6 model on the test CPUs
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/inforelax_v1
for t in zero,width exact noise round scale pol; do timeout 100 taskset -c 12,13 $B 2 6 2 --seqs 500 --tasks $t >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g6_${t%%,*}.txt 2>&1; done
echo CHAINDONE >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r8_relax/g6_pol.txt

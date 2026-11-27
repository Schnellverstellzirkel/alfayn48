#!/bin/bash
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dvs
t0=$(date +%s); $D/d8q.sh $D/q_k0.txt $D/d8_k0.txt 4; echo "k0 $(( $(date +%s) - t0 )) s"
t0=$(date +%s); $D/d8q.sh $D/q_rest.txt $D/d8_rest.txt 4; echo "rest $(( $(date +%s) - t0 )) s"

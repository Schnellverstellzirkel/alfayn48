#!/bin/bash
export RAYON_NUM_THREADS=1; T=$(mktemp -d -p /tmp/claude-1000)
V="--shapes lines,squares,L,T,S --stages 11,12,13"
for O in "--evalplain" "" "--evalsums"; do s=$(date +%s.%N); /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/td_new3 $T/o.out 1500 5 $V --eval 8 --ahead 2 $O > $T/o.log 2>&1; e=$(date +%s.%N); echo "five shapes ${O:-band values}: $(grep -a -o -- '--eval.*' $T/o.log | cut -c1-140) | whole run $(echo "$e - $s" | bc | cut -c1-5) s"; done
rm -rf $T

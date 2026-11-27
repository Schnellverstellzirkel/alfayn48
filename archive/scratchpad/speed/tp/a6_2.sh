#!/bin/bash
# 2: the reading of that table by gputd (band sums) and by tdlines --eval --evalsums: the same line
T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/a6; A="--shapes lines,squares,L,T,S --stages 5,6,7 --sums 200,400 --big L5@3,P5@3,R6@3,A6@3,L5@4,P5@4,R6@4,A6@4"
g=$(/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/gputd_a6 $T/x.bin 0 7 $A --load $T/g.raw --ahead 2 --evalsums --eval 30 2>&1 | grep -a "eval" | sed "s/^gputd *//; s/| [0-9]* s$//" | tail -1); echo "GPU: $g" | cut -c1-230 > $T/2.log
c=$(/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/tdlines_a6 $T/ev.bin 0 7 $A --load $T/g.raw --ahead 2 --evalsums --eval 30 2>&1 | grep -a "eval" | sed "s/^tdlines *//; s/| [0-9]* s$//" | tail -1); echo "CPU: $c" | cut -c1-230 >> $T/2.log
[ "$g" = "$c" ] && [ -n "$g" ] && echo "same   the GPU reading and tdlines --eval --evalsums with R6 and A6" >> $T/2.log || echo "DIFF   readings" >> $T/2.log

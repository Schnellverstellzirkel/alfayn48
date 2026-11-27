#!/bin/bash
# the check of the new flight (flat tables, ordered kernel, wait and retry): CPU against flight
D="--plyempty 0:5,1:5,2:5 --cprob 0.2 --gpuflight 256"; export LUCK=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_v2
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v2_deep48 48 3 $D
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v2_base48 48 3 --gpuflight 256
cd /home/amipo/workspace/Glass-of-water/g2048; bash runs/speed_check_gpucprob.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_v2 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/v2_gpucprob.log 2>&1
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v2_deep 256 3 $D

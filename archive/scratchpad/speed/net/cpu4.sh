#!/bin/bash
export LUCK=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_pt
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh pt_deep_fold 48 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 --fold
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh pt_deep 48 3 --plyempty 0:5,1:5,2:5 --cprob 0.2
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh pt_base_fold 48 3 --fold

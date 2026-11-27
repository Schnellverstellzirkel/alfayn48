#!/bin/bash
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
for v in v17 v18; do LUCK=$N/luck_$v PLY=3 TMO=120 $N/deep4.sh c18$v 16 3 --fold; done

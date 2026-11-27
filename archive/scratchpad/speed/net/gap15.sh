#!/bin/bash
# gap15.sh: v10 with the upload log, with and without the profile (rung 3 at --cprob 0.05, 64 games)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
G2048_UPLOG=$N/up_prof.txt G2048_GPUPROF=1 LUCK=$N/luck_uplog PLY=4 TMO=80 $N/deep4.sh uplogp_$RANDOM 64 3 $D --gpuflight 256
G2048_UPLOG=$N/up_plain.txt LUCK=$N/luck_uplog PLY=4 TMO=80 $N/deep4.sh uplog_$RANDOM 64 3 $D --gpuflight 256

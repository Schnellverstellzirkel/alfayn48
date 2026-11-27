#!/bin/bash
G2048_TTBITS=12 G2048_LCBITS=13 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep.sh cpu_deep_fold_t12l13 48 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 --fold
G2048_TTBITS=14 G2048_LCBITS=16 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep.sh cpu_deep_fold_t14l16 48 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 --fold
G2048_TTBITS=16 G2048_LCBITS=18 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep.sh cpu_deep_fold_t16l18 48 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 --fold

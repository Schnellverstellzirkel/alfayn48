#!/bin/bash
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep.sh gpu_deep 48 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 --gpuflight 256
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep.sh gpu_base 48 3 --gpuflight 256
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep.sh gpu_deep_512 512 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 --gpuflight 256
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep.sh gpu_base_512 512 3 --gpuflight 256

#!/bin/bash
# the second GPU gap: version 4 (combine by noted slots, guaranteed table size, parts): same bytes, time, steps; larger flights; 6-ply; the full player
D="--plyempty 0:5,1:5,2:5 --cprob 0.2"; export LUCK=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_v4
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v4_deep48 48 3 $D --gpuflight 256
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v4_base48 48 3 --gpuflight 256
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v4_deep 256 3 $D --gpuflight 256
LUCK=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_v2 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v2b_deep 256 3 $D --gpuflight 256
G2048_GPUPROF=1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v4prof_deep 256 3 $D --gpuflight 256
cd /home/amipo/workspace/Glass-of-water/g2048
PLAYER_BIN=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_v4 /usr/bin/time -f "flight: %e s wall, %U s user" bash runs/player.sh 64 31 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/full_gpu.out /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 --gpuflight 256 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/full_gpu.log 2>&1
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v4_deep_k512 512 3 $D --gpuflight 512
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v4_deep_k1024 512 3 $D --gpuflight 1024
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/deep2.sh v4_six 64 3 --plyempty 0:6,1:6,2:6 --cprob 0.2 --gpuflight 256
bash runs/speed_check_gpucprob.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_v4 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/v4_gpucprob.log 2>&1

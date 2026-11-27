#!/bin/bash
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/blk0
bash $D/plain.sh f94 /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
bash $D/plain.sh blk0s $D/blk0s_f94.bin
bash $D/plain.sh blk0a $D/blk0a_f94.bin

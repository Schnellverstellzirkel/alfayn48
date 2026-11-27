#!/bin/bash
# tp4.sh K...: the audit of --play 2 on the fine-tuning inputs, one thread
cd /home/amipo/workspace/Glass-of-water/g2048; export RAYON_NUM_THREADS=1; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp
A="8 72 --shapes lines,squares,L,T,S --stages 11,12,13 --load /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/ft_load.bin --play 2 --target search --beta 0.3 --restart 0.5 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/ft_pool.bin"
for K in "$@"; do G2048_PLAYAUDIT=$K /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/td_new15 $T/a$K.bin $A 2>&1 > /dev/null | grep -a "play audit" | cut -c1-330; done

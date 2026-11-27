#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_cls; cd /home/amipo/workspace/Glass-of-water/g2048
python3 $D/cross.py x
for k in a b; do $S/tech_env.sh $S/tech_luck_cls /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1 1 3 --score $D/cr_$k.txt > $D/cr_$k.out 2> $D/cr_$k.err; done
python3 $D/cross.py y

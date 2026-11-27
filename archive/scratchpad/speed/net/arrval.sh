#!/bin/bash
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
. $N/player_frozen.conf; env | grep -E "G2048_(SUMSPLIT|TIGHT|TMAP)" | tr "\n" " "; echo
for f in $N/ar_*_310*.arr; do $N/arrval /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin $f ${f%.arr}.v; done
python3 -I $N/arrcmp.py 31001 31002

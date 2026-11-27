#!/bin/bash
# d21watch.sh: every second save of weights/d21.bin (30 minutes), copy it and score it at 3-ply table-free (chainR.sh)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=/mnt/steamlibrary/g2048math/distill
last=$(stat -c %Y weights/d21.bin); n=0
while pgrep -f "train_gpu d21" >/dev/null; do
  sleep 60; m=$(stat -c %Y weights/d21.bin)
  [ "$m" = "$last" ] && continue
  last=$m; n=$((n + 1)); [ $((n % 2)) = 0 ] || continue
  sleep 90; cp weights/d21.bin $D/d21_s$n.bin; echo "$(date +%H:%M) d21_s$n.bin copied" >> $S/net_eval.txt
  bash $S/chainR.sh d21_s$n.bin; bash $S/chainRs.sh d21_s$n.bin 4
done
echo "$(date +%H:%M) d21 trainer ended" >> $S/net_eval.txt

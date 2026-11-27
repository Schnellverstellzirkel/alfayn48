#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
for n in d11.bin.e1 d11.bin.e2 d11.bin; do t=$(echo $n | tr . _)
  FQGB=9 bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/fq3.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tfl_${t}_3.log env G2048_NETSHARE=0 PLAYER_NET=/mnt/steamlibrary/g2048math/distill/$n bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tflight.sh $t 3 1000 /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
  echo "$n: $(python3 runs/speed_splitfit.py /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tfl_${t}_3 6 --pair /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tf_base_3 2>&1 | tail -1 | cut -c1-150)" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/distill11_eval.txt
done

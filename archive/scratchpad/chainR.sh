#!/bin/bash
# chainR.sh NAME: one --rel snapshot at 3-ply table-free on the CPU (same bytes as the flight), seed 3, paired with the plain f94
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
n=$1; t=$(echo $n | tr . _)
runs/qrun.sh net 3 9 --membound -- env G2048_NETSHARE=0 PLAYER_NET=/mnt/steamlibrary/g2048math/distill/$n bash $S/tcpu.sh $t 3 1000 /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin > $S/tfl_${t}_3.log 2>&1
echo "$n: $(python3 runs/speed_splitfit.py $S/tfl_${t}_3 6 --pair $S/tf_base_3 2>&1 | tail -1 | cut -c1-150)" >> $S/net_eval.txt

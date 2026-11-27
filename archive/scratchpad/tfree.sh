#!/bin/bash
# tfree.sh TAG SEED N [luck flags]: the network alone from its 16384 boards, two stages (to 31744, then six continuations), luck-adjusted
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0
T=$1; SD=$2; N=$3; shift 3; t0=$(date +%s)
PLAYER_CONF=$S/player_net.conf PLAYER_BIN=$S/luck_tabplay7 bash runs/speed_split.sh $N $SD $S/tf_${T}_$SD 31744 6 /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --fold "$@" 2>&1 | tail -4 | cut -c1-260
echo "$T seed $SD: $(( $(date +%s) - t0 )) s"

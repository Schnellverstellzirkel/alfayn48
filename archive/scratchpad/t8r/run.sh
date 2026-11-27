#!/bin/bash
# t8r (networks agent 2026-11-23, coordinator after the architecture agent's common-luck read of t8w: +1.24 +- 0.75 common, -0.30 plain,
# one seed and pool): t8w rebuilt (the same fit, $S/t0/t8.sh, then the same offset), then 1,000 pairs on a fresh seed (43) and a fresh pool
# (pools/r3_16384_20479.bin, rung-3 boards with tile sums 16430 to 20476, not used before by my gates), f94 against t8w, the same binary
# and conf as the first read (luck_v22f), traced; read once at 1,000, plain and with the common f94 column (luckcol_live u2), by stage.
cd /home/amipo/workspace/Glass-of-water/g2048
B=/mnt/steamlibrary/g2048math/bin/luck_v22f; P=/mnt/steamlibrary/g2048math/pools/r3_16384_20479.bin
if [ ! -f /mnt/steamlibrary/g2048math/nets/t8w_f94.bin ]; then
  runs/qrun.sh net 4 12 --value 58 -- bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t0/t8.sh > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t8r/fit.txt 2>&1 || exit 1
  python3 -c "
import numpy as np; TL = 8 << 24; w = np.memmap('/mnt/steamlibrary/g2048math/nets/t8w_raw.bin', dtype=np.float32, mode='r+'); w[8*TL:9*TL] += np.float32((91579 - 1513980) / 64); w.flush()"
  mv /mnt/steamlibrary/g2048math/nets/t8w_raw.bin /mnt/steamlibrary/g2048math/nets/t8w_f94.bin
fi
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 --value 58 -- env G2048_HUGE=0 PLAYER_BIN=$B bash runs/player.sh 1000 43 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t8r/f94.out $P --trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t8r/f94.tr --tracex > /dev/null 2>&1
runs/qrun.sh net 2 12 --gpu 6800 --value 58 -- env G2048_HUGE=0 G2048_NETSHARE=0 PLAYER_BIN=$B PLAYER_NET=/mnt/steamlibrary/g2048math/nets/t8w_f94.bin bash runs/player.sh 1000 43 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t8r/t8w.out $P --trace /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t8r/t8w.tr --tracex > /dev/null 2>&1
echo "games done $(date +%H:%M)"

#!/bin/bash
# arrive.sh UNTIL_EPOCH (architecture agent, 2026-11-22 04:30; the networks agent's ask): what ul (UMPLY K=2 below 28672) hands to
# 28672. Base (luck_v22p) and ul (luck_umf4, UMFORCED, K=2, UMPLYB=0:28672) on the frozen conf, 500 games from empty, seeds 31001 and
# 31002, with --trace --tracex; the --out of each run is checked against the pair outputs; arrive.py keeps the 28672 arrival boards and
# their features, then the traces are deleted (128 MB each)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P0=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_frozen.conf
for seed in 31001 31002; do for arm in base ul; do T=ar_${arm}_$seed; [ -s $N/$T.arr ] && continue
  [ $(( END - $(date +%s) )) -lt 800 ] && { echo "$T: no time left"; exit 0; }
  unset G2048_UMPLY G2048_UMPLYB
  if [ $arm = base ]; then B=$M/bin/luck_v22p; F=0; else B=$N/luck_umf4; F=1; export G2048_UMPLY=2 G2048_UMPLYB=0:28672; fi
  G2048_UMFORCED=$F PLAYER_BIN=$B timeout $(( END - $(date +%s) - 5 )) bash runs/player.sh 500 $seed $N/$T.out $P0 --trace $N/$T.tr --tracex > /dev/null 2>&1
  [ -s $N/upe_${arm}_$seed.out ] && { cmp -s $N/$T.out $N/upe_${arm}_$seed.out && echo "$T: same bytes as upe_${arm}_$seed" || echo "$T: DIFFERENT from upe_${arm}_$seed"; }
  python3 -I $N/arrive.py $N/$T.tr $N/$T.out $N/$T.arr && rm -f $N/$T.tr; done; done

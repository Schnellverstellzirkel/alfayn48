#!/bin/bash
# memfake.sh: memory of the flight's game tables and of the host network, CPU stand-in for the card (G2048_FAKEGPU=1), the live player
# (copy of runs/player.conf at 21:40: luck_v22f tree + blkz + UMFORCED), scratch build luck_mem, 32 games of entry_28672, seed 11
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live2.conf PLAYER_BIN=$N/luck_mem G2048_FAKEGPU=1
for spec in "base:" "drop:G2048_NETDROP=1" "shrink:G2048_TSHRINK=1" "clear16k:G2048_TCLEAR=16384" "malloc:MALLOC_MMAP_THRESHOLD_=131072"; do T=${spec%%:*}; E=${spec#*:}
  env $E /usr/bin/time -f "$T ($E): %e s wall, %U s user, %M kB max resident" bash runs/player.sh 32 11 $N/mf_$T.out $M/pools/entry_28672.bin 2>&1 | grep -E "max resident|panicked|failed"
  grep -h "memory (architecture\|server busy" $N/mf_$T.log | sed 's/.*the server busy/server busy/' | cut -c1-330
  [ $T = base ] || { cmp -s $N/mf_base.out $N/mf_$T.out && echo "$T: same bytes as base" || echo "$T: DIFFERENT"; }; done

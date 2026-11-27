#!/bin/bash
# gwchk.sh (architecture agent, 2026-11-24): N/luck_gw = shared tree with the data agent's sampled weight check (src/repr_gpushare.rs
# ab4abbc1c21c), the pool fix, the pgfix and --first. 100 games of entry_28672 seed 7 as a card client of the shared f94 server, default and
# with G2048_GPUWFULL=1; both must give b4d82e9809. Prints the weight-check line of each (full while the server has no .verified file).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_gw
for m in def full; do t0=$(date +%s); ( [ $m = full ] && export G2048_GPUWFULL=1; bash runs/player.sh 100 7 $N/gw_$m.out $M/pools/entry_28672.bin > $N/gw_$m.txt 2>&1 )
  echo "$m: $(( $(date +%s) - t0 )) s wall, md5 $(md5sum < $N/gw_$m.out | cut -c1-10) | $(grep -hi "shared weights\|checked" $N/gw_$m.log | head -1 | cut -c1-200)"; done
echo "slot exit $(date +%H:%M)"

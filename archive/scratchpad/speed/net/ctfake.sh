#!/bin/bash
# ctfake.sh (architecture agent, 2026-11-23, idea 1): G2048_CARDTREE=1 with the CPU fake server (G2048_FAKEGPU=1, src/cardtree.rs tree_walk),
# against the fake server's kind-2 path. 20 games of entry_28672 seed 7, live conf, N/luck_ct. Both must equal the first 20 lines of lvchk's
# card run (lv_off1.out, the same games and seed).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_ct G2048_FAKEGPU=1; unset G2048_GPUW
for m in off on; do t0=$(date +%s); ( [ $m = on ] && export G2048_CARDTREE=1; bash runs/player.sh 20 7 $N/ctf_$m.out $M/pools/entry_28672.bin > $N/ctf_$m.txt 2>&1 )
  echo "$m: $(( $(date +%s) - t0 )) s, $(wc -l < $N/ctf_$m.out) lines, $(cmp -s $N/ctf_$m.out <(head -20 $N/lv_off1.out) && echo 'same bytes as the card run' || echo 'DIFFERENT from the card run')"; done
grep -h "requests to the GPU" $N/ctf_off.log $N/ctf_on.log | cut -c1-140

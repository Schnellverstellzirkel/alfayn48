#!/bin/bash
# enschk.sh UNTIL (architecture agent, 2026-11-23): who calls GS::ensure and how much each walks (G2048_ENSCOUNT=1, N/luck_ens = luck_pq + counters).
# Card client, live player_live7.conf, 200 games of entry_28672 seed 41, G2048_LUCKPQ=1; the .out against the first 200 lines of perfcl's pc.out.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_ens G2048_ENSCOUNT=1 G2048_LUCKPQ=1
bash runs/player.sh 200 41 $N/ens.out $M/pools/entry_28672.bin > /dev/null 2>&1
grep -h "requests to the GPU" $N/ens.log | tr ';' '\n' | grep "ensure from"
cmp -s $N/ens.out <(head -200 $N/pc.out) && echo "200 games: same bytes as perfcl's first 200" || echo "200 games: differ from perfcl's first 200 (check the line order)"

#!/bin/bash
# seqchk.sh (architecture agent, 2026-11-23): luck --first byte checks, CPU path (PLAYER_FLIGHT=0 = the card's bytes). N/luck_seq = shared
# src of 23:15 (pgfix merged, --first). (a) 40 games entry_28672 seed 7 = the first 40 lines of pg_live.out (b4d82e9809 run); (b) 20 with
# --first 0 then 20 with --first 20, concatenated = (a); (c) --follow of ca_cut's base, 10 + 10 games split28672 seed 51 = the first 20 base lines.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_seq PLAYER_FLIGHT=0
E=$M/pools/entry_28672.bin; S=$M/pools/own/split28672.bin; D=$N/ca_cut
bash runs/player.sh 40 7 $N/sq_a.out $E > /dev/null 2>&1; cmp -s $N/sq_a.out <(head -40 $N/pg_live.out) && echo "(a) same as pg_live" || echo "(a) DIFFERS from pg_live"
bash runs/player.sh 20 7 $N/sq_b0.out $E --first 0 > /dev/null 2>&1; bash runs/player.sh 20 7 $N/sq_b1.out $E --first 20 > /dev/null 2>&1
cmp -s <(cat $N/sq_b0.out $N/sq_b1.out) $N/sq_a.out && echo "(b) chunks = one run" || echo "(b) chunks DIFFER"
for k in 0 10; do bash runs/player.sh 10 51 $N/sq_c$k.out $S --first $k --follow $D/base.tr:$D/base.out:27648 > /dev/null 2>&1; done
cmp -s <(cat $N/sq_c0.out $N/sq_c10.out) <(head -20 $D/base.out) && echo "(c) follow chunks = base" || echo "(c) follow chunks DIFFER"
echo "slot exit $(date +%H:%M)"

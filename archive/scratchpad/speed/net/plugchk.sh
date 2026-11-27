#!/bin/bash
# plugchk.sh (architecture agent, 2026-11-23, THEORY 9.79): luck_plug = live src (luck_v23) + G2048_LEAFPLUG (crate24). Stand-in and CPU path.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_plug; P=$N/p31u.bin
same() { cmp -s $N/$1.out $N/$2.out && echo "$3: same bytes" || echo "$3: DIFFERENT"; }
G2048_FAKEGPU=1 bash runs/player.sh 30 41 $N/pg_off.out $M/pools/entry_28672.bin > /dev/null 2>&1; same pg_off d_live "plug, nothing set, against live (28672)"
G2048_FAKEGPU=1 PLAYER_BIN=$M/bin/luck_v23 bash runs/player.sh 40 41 $N/pg_base.out $P > /dev/null 2>&1
G2048_FAKEGPU=1 G2048_LEAFPLUG=0:31744 bash runs/player.sh 40 41 $N/pg_p0.out $P > /dev/null 2>&1; same pg_p0 pg_base "P 0 against live (31744 pool, 40 games)"
G2048_FAKEGPU=1 G2048_LEAFPLUG=7600:31744 bash runs/player.sh 40 41 $N/pg_1x.out $P > /dev/null 2>&1
PLAYER_FLIGHT=0 G2048_LEAFPLUG=7600:31744 bash runs/player.sh 40 41 $N/pg_1xc.out $P > /dev/null 2>&1; same pg_1x pg_1xc "P 7600 stand-in against CPU path"
echo "P 7600 against live: $(paste -d' ' <(awk '{print $3, $NF}' $N/pg_base.out) <(awk '{print $3, $NF}' $N/pg_1x.out) | awk '$1!=$3 || $2!=$4' | wc -l) of 40 games differ"

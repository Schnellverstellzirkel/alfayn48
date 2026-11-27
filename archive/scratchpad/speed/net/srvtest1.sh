#!/bin/bash
# srvtest.sh TAG SERVERS (architecture agent, 2026-11-22; coresc.sh with luck_srv, G2048_SERVERS server threads): the live player (copy of runs/player.conf of 01:14, luck_dropin1 with no setting),
# 500 games from empty, seed 30001, against p4s_30001.out, on the cores this job was given; samples the card every 5 s
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; T=$1; export G2048_SERVERS=$2
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live3.conf PLAYER_BIN=$N/luck_srv
echo "$T start $(date +%T), cpus $(grep Cpus_allowed_list /proc/self/status | cut -f2)"
( while sleep 5; do nvidia-smi --query-gpu=utilization.gpu,power.draw --format=csv,noheader,nounits; done ) > $N/$T.smi & SP=$!
/usr/bin/time -f "$T: %e s wall, %U s user" bash runs/player.sh 500 30001 $N/$T.out $P/pool_start.bin 2>&1 | grep -E "wall|panicked|failed"
kill $SP; awk -F', ' '{u+=$1; w+=$2; n++} END {printf "card: %.0f%% busy, %.0f W on average over %d samples\n", u/n, w/n, n}' $N/$T.smi
grep -h "server busy" $N/$T.log | sed 's/.*requests to the GPU/requests/' | cut -c1-200
cmp -s $P/p4s_30001.out $N/$T.out && echo "$T: same bytes as p4s_30001" || echo "$T: DIFFERENT from p4s_30001"

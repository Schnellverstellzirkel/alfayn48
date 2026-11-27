#!/bin/bash
# whole player with and without --tend 32256:6:0.02, 1,000 arrival boards at 31744, seed 7, flight (the end searcher runs on the CPU inside the flight process; flight = CPU path checked on 32 games)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; P=$M/pools/f94_3ply_31744.bin
t0=$(date +%s)
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env PLAYER_BIN=$S/tech_luck3 bash runs/player.sh 1000 7 $S/tw_base_7.out $P > $S/tw_base_7_q.txt 2>&1
t1=$(date +%s)
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env PLAYER_BIN=$S/tech_luck3 bash runs/player.sh 1000 7 $S/tw_tend_7.out $P --tend 32256:6:0.02 > $S/tw_tend_7_q.txt 2>&1
t2=$(date +%s)
echo "tend in the whole player, 31744 boards, seed 7: base $((t1 - t0)) s, tend $((t2 - t1)) s | $(python3 runs/luckfit.py $S/tw_base_7.out --pair $S/tw_tend_7.out 2>&1 | tail -1)" >> $S/net_eval.txt

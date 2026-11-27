#!/bin/bash
# extension of the --tend whole-player read: seed 8, all 3,686 arrival boards; --tend arm on the CPU path, base arm on the flight
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; P=$M/pools/f94_3ply_31744.bin
runs/qrun.sh net 3 10 --membound --shared f94:6 -- env PLAYER_BIN=$S/tech_luck3 PLAYER_FLIGHT=0 bash runs/player.sh 3686 8 $S/tw_tend_8.out $P --tend 32256:6:0.02 > $S/tw_tend_8_q.txt 2>&1 &
until [ -s $S/tracedone.txt ]; do sleep 20; done
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env PLAYER_BIN=$S/tech_luck3 bash runs/player.sh 3686 8 $S/tw_base_8.out $P > $S/tw_base_8_q.txt 2>&1
wait
cat $S/tw_base_7.out $S/tw_base_8.out > $S/tw_base_78.out; cat $S/tw_tend_7.out $S/tw_tend_8.out > $S/tw_tend_78.out
echo "tend seed 8: $(python3 runs/luckfit.py $S/tw_base_8.out --pair $S/tw_tend_8.out 2>&1 | tail -1)" >> $S/net_eval.txt
echo "tend seeds 7+8: $(python3 runs/luckfit.py $S/tw_base_78.out --pair $S/tw_tend_78.out 2>&1 | tail -1)" >> $S/net_eval.txt

#!/bin/bash
# line (e): f94 against e20 (f94 with tables 7 to 10 from d20_s8) at rung 3, table-free, on the flight, from the 3,686 arrival boards at 31744, one game a board, seeds 7 8 9
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
F="--plyempty 0:5,1:5,2:5 --cprob 0.05 --gpuflight 256"
for sd in 7 8 9; do
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$S/player_net.conf PLAYER_BIN=$S/luck_flight PLAYER_PLY=4 bash runs/player.sh 3686 $sd $S/e20_f94_$sd.out $M/pools/f94_3ply_31744.bin $F > $S/e20_f94_$sd.log 2>&1
runs/qrun.sh net 2 10 --gpu 6800 -- env G2048_HUGE=0 G2048_NETSHARE=0 PLAYER_NET=$M/distill/e20.bin PLAYER_CONF=$S/player_net.conf PLAYER_BIN=$S/luck_flight PLAYER_PLY=4 bash runs/player.sh 3686 $sd $S/e20_e20_$sd.out $M/pools/f94_3ply_31744.bin $F > $S/e20_e20_$sd.log 2>&1
echo "seed $sd: $(python3 runs/luckfit.py $S/e20_f94_$sd.out --pair $S/e20_e20_$sd.out 2>&1 | tail -1 | cut -c1-200)" >> $S/e20_fit.txt
done

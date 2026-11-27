#!/bin/bash
# empty-board table-free reading of d20_s8 with rung 3 at cprob 0.05, CPU path (same bytes as the flight), seeds 3 then 4
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for sd in 3 4; do
  runs/qrun.sh net 3 9 --membound -- env G2048_NETSHARE=0 PLY=4 PLAYER_NET=/mnt/steamlibrary/g2048math/distill/d20_s8.bin bash $S/tcpu.sh e_d20s8 $sd 1000 $S/pool_start.bin --plyempty 0:5,1:5,2:5 --cprob 0.05 > $S/tfl_e_d20s8_$sd.log 2>&1
  echo "empty d20_s8 seed $sd: $(python3 runs/speed_splitfit.py $S/tfl_e_d20s8_$sd 6 --pair $S/tfl_e_r3c05_$sd 2>&1 | tail -1 | cut -c1-150)" >> $S/net_eval.txt
done

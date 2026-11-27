#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
[ -s $S/pd/pool30592.bin ] || runs/qrun.sh net 2 7 --shared f94:6 --value 60 --est 7200 -- $S/pd/ptstep.sh pool
[ -s $S/pd/pool30592.bin ] || { echo "ptchain: no pool"; exit 1; }
echo "pool: $(( $(stat -c %s $S/pd/pool30592.bin) / 8 )) boards"
runs/qrun.sh net 2 7 --shared f94:6 --value 60 --est 7200 -- $S/pd/ptstep.sh A &
sleep 3
runs/qrun.sh net 2 5 --value 60 --est 7200 -- $S/pd/ptstep.sh B &
wait
python3 runs/luckfit.py $S/pd/pt_A.out --pair $S/pd/pt_B.out

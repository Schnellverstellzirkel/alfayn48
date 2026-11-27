#!/bin/bash
# whole player at rung 4 against rung 3, paired, 1,000 games from the 16384 pool (one per board of leaf_f94_16384.bin, 49,152 boards), flight, luck_v22, seed 7
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; P=$M/pools/leaf_f94_16384.bin
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
f() { local t0=$(date +%s); runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$2 bash runs/player.sh 1000 7 $1 $P > $1.q 2>&1; echo $(( $(date +%s) - t0 )); }
t3=$(f $S/r4_base.out runs/player.conf); t4=$(f $S/r4_test.out $S/player_r4.conf)
r=$(python3 runs/luckfit.py $S/r4_base.out --pair $S/r4_test.out 2>&1 | tail -1); echo "seed 7: $r" > $S/r4_fit.txt
log "**whole player at rung 4 against rung 3, from the 16384 pool, 1,000 paired games, seed 7, flight (rung 3 $t3 s, rung 4 $t4 s), rung 4 minus rung 3: $r**"
echo done

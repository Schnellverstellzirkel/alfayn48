#!/bin/bash
# architecture agent 2026-11-27 01:00: data's after-31744 batch 0 (opt3/w32pi/pool0_000..010.bin, 20,654,262 boards) under the stack5 player
# (blpi5.sh, runs/player_stack5bl.conf, luck_v42, BLIST=1:live), one card job at value 62; then every pool must have its blist and miss file,
# and w32pi/blist0.done is touched (data's waiter w32pi_wait1.sh reads it). 01:45 (coordinator: the card stays full with the headline for hours):
# on the CPU path (PLAYER_FLIGHT=0, --fold), 3 cores, --gpu 0; bl5chk_cpu gave stack5's own move, code and table on 2,092 of 2,092 boards this way.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; D=$S/opt3/w32pi
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
k=$(ls $D/pool0_*.bin | wc -l); echo "w32b0: $k pool files, $(( $(cat $D/pool0_*.bin | wc -c) / 8 )) boards ($(date +%H:%M))"
PLAYER_FLIGHT=0 runs/qrun.sh speed 3 8 --timed --gpu 0 --shared f94:6 --value 62 --est 10800 --env BATCH=0 --env PIDIR=w32pi -- bash $A/blpi5.sh 0 $((k - 1))
miss=0; for p in $D/pool0_*.bin; do o=$D/blist$(basename $p .bin | cut -c5-); [ -s $o.txt ] && [ -f $o.miss ] || miss=$((miss + 1)); done
[ $miss -eq 0 ] || { echo "w32b0: $miss pool files without their blist or miss file, no done marker ($(date +%H:%M))"; exit 3; }
touch $D/blist0.done; echo "w32b0: blist0.done ($(date +%H:%M)): $(cat $D/blist0_*.txt | wc -l) lines, $(cat $D/blist0_*.txt | awk '$4==9' | wc -l) with MOVE 9, $(cat $D/blist0_*.miss | wc -l) store misses"

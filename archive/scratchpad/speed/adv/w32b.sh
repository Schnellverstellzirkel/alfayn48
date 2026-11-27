#!/bin/bash
# architecture agent 2026-11-27 01:00: data's after-31744 batch B (opt3/w32pi/poolB_NNN.bin; w32b.sh B, generalized from w32b0.sh 2026-11-27 03:00) under the stack5 player
# (blpi5.sh, runs/player_stack5bl.conf, luck_v42, BLIST=1:live), one card job at value 62; then every pool must have its blist and miss file,
# and w32pi/blist${B}.done is touched (data's waiter w32pi_wait1.sh reads it). 01:45 (coordinator: the card stays full with the headline for hours):
# on the CPU path (PLAYER_FLIGHT=0, --fold), 3 cores, --gpu 0; bl5chk_cpu gave stack5's own move, code and table on 2,092 of 2,092 boards this way.
B=${1:?batch}; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; D=$S/opt3/w32pi
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
k=$(ls $D/pool${B}_*.bin | wc -l); echo "w32b$B: $k pool files, $(( $(cat $D/pool${B}_*.bin | wc -c) / 8 )) boards ($(date +%H:%M))"
PLAYER_FLIGHT=0 runs/qrun.sh speed 3 8 --timed --gpu 0 --shared f94:6 --value 62 --est 10800 --env BATCH=$B --env PIDIR=w32pi -- bash $A/blpi5.sh 0 $((k - 1))
miss=0; for p in $D/pool${B}_*.bin; do o=$D/blist$(basename $p .bin | cut -c5-); [ -s $o.txt ] && [ -f $o.miss ] || miss=$((miss + 1)); done
[ $miss -eq 0 ] || { echo "w32b$B: $miss pool files without their blist or miss file, no done marker ($(date +%H:%M))"; exit 3; }
touch $D/blist${B}.done; echo "w32b$B: blist${B}.done ($(date +%H:%M)): $(cat $D/blist${B}_*.txt | wc -l) lines, $(cat $D/blist${B}_*.txt | awk '$4==9' | wc -l) with MOVE 9, $(cat $D/blist${B}_*.miss | wc -l) store misses"

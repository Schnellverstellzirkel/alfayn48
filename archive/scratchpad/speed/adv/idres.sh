#!/bin/bash
# architecture agent 2026-11-25: rerun chunks of an identity arm (ARM CHUNK...), then concatenate all 8 chunks in order into id_ARM.out
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; arm=$1; shift
if [ "$arm" = h ]; then export G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=3; fi
for k in "$@"; do t1=$(date +%s)
  PLAYER_BIN=$A/luck_v30c runs/player.sh 250 20261125 $A/id_${arm}_c$k.out "" --first $k > /dev/null || { echo "arm $arm chunk $k FAILED"; tail -3 $A/id_${arm}_c$k.log; exit 3; }
  echo "arm $arm chunk $k: $(( $(date +%s) - t1 )) s | $(grep -h 'luck | memory' $A/id_${arm}_c$k.log | cut -c15-120)"; done
rm -f "${A:?}/id_$arm.out"; for k in 0 250 500 750 1000 1250 1500 1750; do cat $A/id_${arm}_c$k.out >> $A/id_$arm.out; done
echo "arm $arm: $(wc -l < $A/id_$arm.out) games"; python3 runs/luckfit.py $A/id_$arm.out --line

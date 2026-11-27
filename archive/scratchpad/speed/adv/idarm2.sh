#!/bin/bash
# architecture agent 2026-11-25: one arm of the from-empty identity check (live conf, 2,000 games of seed 20261125 as 8 chunks of 250 with
# --first, one fresh process each): ARM u = uni8q, s = the store alone, h = the store in 32512..32848 beside uni8q (uni8q advises below)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; t0=$(date +%s)
if [ "$1" = h ]; then export G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=3; fi
if [ "$1" = s ]; then export PLAYER_DROP=uni8q G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=3 G2048_CSALONE=1 G2048_CSEPS=0.0002; fi
rm -f "${A:?}/id_$1.out"
for k in 0 250 500 750 1000 1250 1500 1750; do t1=$(date +%s)
  PLAYER_BIN=$A/luck_v30c runs/player.sh 250 20261125 $A/id_$1_c$k.out "" --first $k > /dev/null || { echo "arm $1 chunk $k FAILED"; tail -3 $A/id_$1_c$k.log; exit 3; }
  cat $A/id_$1_c$k.out >> $A/id_$1.out; echo "arm $1 chunk $k: $(( $(date +%s) - t1 )) s | $(grep -h 'luck | memory' $A/id_$1_c$k.log | cut -c15-120)"; done
echo "arm $1: $(( $(date +%s) - t0 )) s for $(wc -l < $A/id_$1.out) games"; python3 runs/luckfit.py $A/id_$1.out --line

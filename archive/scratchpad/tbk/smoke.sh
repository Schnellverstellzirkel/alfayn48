#!/bin/bash
# networks agent 2026-11-25: smoke of --tiebreak in the live player (16 games from pl_30720, three arms in one run): time and counts
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
PLAYER_BIN=$S/tbk/luck_tb bash runs/player.sh 16 7001 $S/tbk/smoke.out $S/pl_30720.bin --arms C:0:- --arms S1:0:- --armopt S1:tiebreak=cut:700:0:65536 \
  --arms S2:0:- --armopt S2:tiebreak=surv:700:0:65536:10:2
grep -E 'tiebreak|armopt|per game per core|gpuflight' $S/tbk/smoke.log | cut -c1-250
for a in S1 S2; do python3 runs/luckfit.py $S/tbk/smoke.C.out --pair $S/tbk/smoke.$a.out | tail -1; done

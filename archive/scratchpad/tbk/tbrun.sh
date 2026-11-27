#!/bin/bash
# networks agent 2026-11-25: root tie-break arms in the live player, 2,000 paired games from POOL, one process: C, S1 at M 300 and 700
# (CUT/OFF), S2 at M 300 and 700 (exact survival over 10 new tiles on afterstates with at most 4 empty cells)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; P=$1; N=$2; O=$S/tbk/$N.out
PLAYER_BIN=$S/tbk/luck_tb bash runs/player.sh 2000 7101 $O $P --arms C:0:- \
  --arms S1a:0:- --armopt S1a:tiebreak=cut:300:0:65536 --arms S1b:0:- --armopt S1b:tiebreak=cut:700:0:65536 \
  --arms S2a:0:- --armopt S2a:tiebreak=surv:300:0:65536:10:4 --arms S2b:0:- --armopt S2b:tiebreak=surv:700:0:65536:10:4
grep -E 'tiebreak|per game per core' $S/tbk/$N.log | cut -c1-250
for a in S1a S1b S2a S2b; do echo "$N $a: $(python3 runs/luckfit.py $S/tbk/$N.C.out --pair $S/tbk/$N.$a.out | tail -1)"; done

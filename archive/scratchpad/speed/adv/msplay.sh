#!/bin/bash
# architecture agent 2026-11-25: the two-store play arm again (luck_cs14, G2048_MSMISS=1), chunks given, from empty, live conf, seed 20261125:
# its out must equal fe_play_cK.out; the msplay lines (TABLE GAME MOVE SUM BOARD MASK INSET) go to msplay_cK.txt
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP
export G2048_MSTORE=$A/u8m_Call.cs:1,$A/u6m_9999.cs:3 G2048_MSMISS=1
for k in "$@"; do t1=$(date +%s)
  PLAYER_BIN=$A/luck_cs14 runs/player.sh 250 20261125 $A/fe_mp_c$k.out "" --first $k > /dev/null || { echo "msplay chunk $k FAILED"; tail -3 $A/fe_mp_c$k.log; exit 3; }
  grep -h '^msplay' $A/fe_mp_c$k.log > $A/msplay_c$k.txt
  echo "msplay chunk $k: $(( $(date +%s) - t1 )) s, $(cmp -s $A/fe_play_c$k.out $A/fe_mp_c$k.out && echo same bytes as the play arm || echo NOT the same bytes as the play arm), $(wc -l < $A/msplay_c$k.txt) msplay lines, $(awk '$7==0' $A/msplay_c$k.txt | wc -l) out of the set"; done
echo "msplay end $(date +%H:%M)"

#!/bin/bash
# architecture agent 2026-11-25: traces of both arms from empty (live conf, seed 20261125, luck_cs14), chunks given, for the first differing
# move of each changed game. ARM ref: no store (its out must equal id_u_cK.out); ARM st: both mask stores and G2048_MSMISS=1 (out must equal
# fe_play_cK.out; the msplay lines go to msplay_cK.txt). Traces: tr/ARM_cK.tr (--trace --tracex)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; arm=$1; shift
if [ $arm = st ]; then export G2048_MSTORE=$A/u8m_Call.cs:1,$A/u6m_9999.cs:3 G2048_MSMISS=1; ref=fe_play; else ref=id_u; fi
for k in "$@"; do t1=$(date +%s)
  PLAYER_BIN=$A/luck_cs14 runs/player.sh 250 20261125 $A/tr/${arm}_c$k.out "" --first $k --trace $A/tr/${arm}_c$k.tr --tracex > /dev/null || { echo "$arm chunk $k FAILED"; tail -3 $A/tr/${arm}_c$k.log; exit 3; }
  [ $arm = st ] && grep -h '^msplay' $A/tr/${arm}_c$k.log > $A/msplay_c$k.txt
  echo "$arm chunk $k: $(( $(date +%s) - t1 )) s, $(cmp -s $A/${ref}_c$k.out $A/tr/${arm}_c$k.out && echo same bytes as $ref || echo NOT the same bytes as $ref)$([ $arm = st ] && echo ", $(wc -l < $A/msplay_c$k.txt) msplay lines")"; done
echo "$arm end $(date +%H:%M)"

#!/bin/bash
# architecture agent 2026-11-25: one mask store from empty, u8m_CD (data's Call + D) in the place of uni8q (table 1), the real uni6x at 3;
# live conf, luck_cs14, seed 20261125, 250-game chunks; MODE chk (the table's advice played, counters) or play; against id_u_cK.out
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; mode=$1; shift
export G2048_MSTORE=$A/u8m_CD.cs:1; [ $mode = chk ] && export G2048_MSCHECK=1
for k in "$@"; do t1=$(date +%s)
  PLAYER_BIN=$A/luck_cs14 runs/player.sh 250 20261125 $A/cd_${mode}_c$k.out "" --first $k > /dev/null || { echo "$mode chunk $k FAILED"; tail -3 $A/cd_${mode}_c$k.log; exit 3; }
  echo "$mode chunk $k: $(( $(date +%s) - t1 )) s, $(diff $A/id_u_c$k.out $A/cd_${mode}_c$k.out | grep -c '^<') of 250 lines differ from uni8q + uni6x | $(grep -h 'luck | memory' $A/cd_${mode}_c$k.log | cut -c15-70)"
  [ $mode = chk ] && grep -h "G2048_MSTORE table" $A/cd_${mode}_c$k.log | cut -c1-330; done
echo "$mode end $(date +%H:%M)"

#!/bin/bash
# architecture agent 2026-11-25: the real-play boards both mask stores miss (check mode with G2048_MSMISS=1, luck_cs14), from empty, live conf,
# seed 20261125, chunks 0 and 250 (the games of the check run), into msmiss.txt (TABLE GAME MOVE BOARD KEY MASK)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP
export G2048_MSTORE=$A/u8m_Call.cs:1,$A/u6m_9999.cs:3 G2048_MSCHECK=1 G2048_MSMISS=1
for k in 0 250; do t1=$(date +%s)
  PLAYER_BIN=$A/luck_cs14 runs/player.sh 250 20261125 $A/fe_miss_c$k.out "" --first $k > /dev/null || { echo "miss chunk $k FAILED"; tail -3 $A/fe_miss_c$k.log; exit 3; }
  echo "miss chunk $k: $(( $(date +%s) - t1 )) s, $(cmp -s $A/id_u_c$k.out $A/fe_miss_c$k.out && echo same bytes as uni8q + uni6x || echo NOT the same bytes), $(grep -c '^msmiss' $A/fe_miss_c$k.log) miss lines"
  grep -h "G2048_MSTORE table" $A/fe_miss_c$k.log | cut -c1-330; done
grep -h '^msmiss' $A/fe_miss_c0.log $A/fe_miss_c250.log > $A/msmiss.txt; echo "miss end $(date +%H:%M)"

#!/bin/bash
# architecture agent 2026-11-25: the 3 bl600 boards without a blist line, alone (pool of 3) under the live conf, then with G2048_LEV=0
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MSCHECK G2048_MSMISS
for v in live lev0; do [ $v = lev0 ] && export G2048_LEV=0
  G2048_MSTORE=$A/u8m_Call.cs:1 G2048_BLIST=3 PLAYER_BIN=$A/luck_cs15 runs/player.sh 3 20261125 $A/bl3_$v.out $A/bl3.bin --srclog $A/bl3_$v.src > /dev/null
  echo "$v: $(grep -c '^blist' $A/bl3_$v.log) blist lines"; grep '^blist' $A/bl3_$v.log; cut -d' ' -f1-4 $A/bl3_$v.out; done

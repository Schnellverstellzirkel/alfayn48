#!/bin/bash
# architecture agent 2026-11-26 15:15: table arms on top of the dvwin stack from own26880 seed 1 (coordinator 15:10: every table arm against
# stack4n, not live, so dvwin and a table's dying-exit fixes are not counted twice). One base and two arms, 5,790 games each, each a paired
# test against the cached live control (so the base also reads the stack on own26880):
#   base  runs/player_stack4n.conf     (u8m_CD + ENVUM + dvwin, luck_v40)
#   u6    runs/player_stack4u6.conf    (the same with Lean's uni6x_ss1b64 in table 3; its swap byte check: chk_u6ss1, clean by the empty-mask rule)
#   st12  runs/player_stack4st12.conf  (the same with Lean's st12i_ss1b64 in table 5), after its swap byte check (uchk2 table 5, 250 games)
# The reads that count: each arm against the base, game by game (runs/pairtest.py look on the treat.out files).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI G2048_DEATHVETO G2048_DEATHVETOALL
P=$M/pools/own/own26880.bin
bash $A/pairretry.sh stack4n_own26880_1 runs/player_stack4n.conf 5790 1 $P --looks 1 --name stack4n_own26880_1 --ram 6 --gpu 900 --value 65 --kind speed > $A/tab_base.txt 2>&1 &
bash $A/pairretry.sh stack4u6_own26880_1 runs/player_stack4u6.conf 5790 1 $P --looks 1 --name stack4u6_own26880_1 --ram 6 --gpu 900 --value 65 --kind speed > $A/tab_u6.txt 2>&1 &
( runs/qrun.sh speed 1 6 --timed --gpu 900 --gshared f94:5800 --shared f94:6 --value 64 --est 1200 -- bash $A/uchk2.sh runs/player_st12ss1.conf 5 st12ss1 own26880 1 $M/traces/base/c_a81d905e0877_own26880_5790_1 250 > $A/st12ss1_chk.txt 2>&1
  grep "uchk" $A/st12ss1_chk.txt | grep -v BAD | cut -c1-330
  grep -q "uchk: 250 games: .* 0 otherwise" $A/st12ss1_chk.txt || { echo "tab26880: st12i swap byte check not clean, no st12 arm $(date +%H:%M)"; exit 3; }
  bash $A/pairretry.sh stack4st12_own26880_1 runs/player_stack4st12.conf 5790 1 $P --looks 1 --name stack4st12_own26880_1 --ram 6 --gpu 900 --value 64 --kind speed > $A/tab_st12.txt 2>&1 ) &
wait
grep -h "^pairtest " $A/tab_base.txt $A/tab_u6.txt $A/tab_st12.txt 2>/dev/null | cut -c1-250
B=$M/pairtest/stack4n_own26880_1/treat.out
for a in stack4u6 stack4st12; do T=$M/pairtest/${a}_own26880_1/treat.out
  if [ -s $B ] && [ -s $T ] && [ "$(wc -l < $B)" = 5790 ] && [ "$(wc -l < $T)" = 5790 ]; then echo "tab26880: $a against the stack base: $(python3 runs/pairtest.py look $B $T 5790 1 1)"; else echo "tab26880: $a or the base incomplete"; fi
done
echo "tab26880 end $(date +%H:%M)"

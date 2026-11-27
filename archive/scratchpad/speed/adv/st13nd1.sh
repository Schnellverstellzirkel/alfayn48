#!/bin/bash
# architecture agent 2026-11-26 14:55: Lean's st13c_nd1 mask (lean_exits/st13c_nd1: st13c_ss1b64's codes only where its set is narrower
# than live or disjoint from it). Coordinator 14:50: measure it on top of the veto, both arms with the veto on; 15:00: dvwin replaces s3veto. (1) uchk2 byte check of the
# mask swap alone (runs/player_st13nd1.conf, table 4, 250 games from own23552 seed 2 against the cached live control). (2) If clean, two
# arms from own23552 seed 2 (5,857 games each) as paired tests against the live control: the base runs/player_stack4n.conf (stack1 =
# u8m_CD + ENVUM, plus dvwin; the free12 store waits for its replay test) and the arm runs/player_stack4nd1.conf (the same plus nd1 in
# table 4), after dvchk.sh shows luck_v40 plays dvwin as luck_dvh. (3) The read that counts: arm against base, paired game by game (runs/pairtest.py look on the two treat.out files).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI
runs/qrun.sh speed 1 6 --timed --gpu 900 --gshared f94:5800 --shared f94:6 --value 64 --est 1200 -- bash $A/uchk2.sh runs/player_st13nd1.conf 4 st13nd1 own23552 2 $M/traces/base/c_a81d905e0877_own23552_5857_2 250 > $A/st13nd1_chk.txt 2>&1
cat $A/st13nd1_chk.txt | grep "uchk" | cut -c1-250
grep -q "uchk: 250 games: .* 0 otherwise" $A/st13nd1_chk.txt || { echo "st13nd1: byte check did not pass cleanly, no paired test $(date +%H:%M)"; exit 3; }
P=$M/pools/own/own23552.bin
until grep -q "^dvchk end" $A/dvchk.txt 2>/dev/null; do sleep 60; done; grep "^dvchk: " $A/dvchk.txt | cut -c1-250
grep -q "^dvchk: 500 games, 0 differ from luck_dvh .*all equal" $A/dvchk.txt || { echo "st13nd1: the dvwin port check did not pass, no paired test $(date +%H:%M)"; exit 3; }
bash $A/pairretry.sh stack4n_own23552_2 runs/player_stack4n.conf 5857 2 $P --looks 1 --name stack4n_own23552_2 --ram 6 --gpu 900 --value 64 --kind speed > $A/st13nd1_base.txt 2>&1 &
bash $A/pairretry.sh stack4nd1_own23552_2 runs/player_stack4nd1.conf 5857 2 $P --looks 1 --name stack4nd1_own23552_2 --ram 6 --gpu 900 --value 64 --kind speed > $A/st13nd1_arm.txt 2>&1 &
wait
grep "^pairtest " $A/st13nd1_base.txt $A/st13nd1_arm.txt | sed 's|.*/st13nd1_||' | cut -c1-250
B=$M/pairtest/stack4n_own23552_2/treat.out; T=$M/pairtest/stack4nd1_own23552_2/treat.out
[ "$(wc -l < $B)" = 5857 ] && [ "$(wc -l < $T)" = 5857 ] || { echo "st13nd1: an arm is incomplete $(date +%H:%M)"; exit 3; }
echo "st13nd1: nd1 on top of the stack (arm against base): $(python3 runs/pairtest.py look $B $T 5857 1 1)"
echo "st13nd1 end $(date +%H:%M)"

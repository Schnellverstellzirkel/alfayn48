#!/bin/bash
# architecture agent 2026-11-26 17:20: Lean's st11k_nd2 (live st11k with the sums1 code only where live advises and the new set is narrower
# or disjoint) on top of the dvwin stack, from own26880 seed 1. (1) uchk2 byte check of the swap on the live conf (runs/player_st11nd2.conf,
# table 2, 250 games). (2) If clean, one arm runs/player_stack4st11nd2.conf at 5,790 games; the base is the finished stack4n_own26880_1 run.
# (3) The read that counts: arm against base, game by game.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI G2048_DEATHVETO G2048_DEATHVETOALL
runs/qrun.sh speed 1 6 --timed --gpu 900 --gshared f94:5800 --shared f94:6 --value 65 --est 1200 -- bash $A/uchk2.sh runs/player_st11nd2.conf 2 st11nd2 own26880 1 $M/traces/base/c_a81d905e0877_own26880_5790_1 250 > $A/st11nd2_chk.txt 2>&1
grep "uchk" $A/st11nd2_chk.txt | grep -v BAD | cut -c1-400
grep -q "uchk: 250 games: .* 0 otherwise" $A/st11nd2_chk.txt || { echo "st11nd2: byte check not clean, no paired test $(date +%H:%M)"; exit 3; }
bash $A/pairretry.sh stack4st11nd2_own26880_1 runs/player_stack4st11nd2.conf 5790 1 $M/pools/own/own26880.bin --looks 1 --name stack4st11nd2_own26880_1 --ram 6 --gpu 900 --value 65 --kind speed > $A/st11nd2_arm.txt 2>&1
grep "^pairtest " $A/st11nd2_arm.txt | cut -c1-250
B=$M/pairtest/stack4n_own26880_1/treat.out; T=$M/pairtest/stack4st11nd2_own26880_1/treat.out
[ "$(wc -l < $T)" = 5790 ] || { echo "st11nd2: the arm is incomplete $(date +%H:%M)"; exit 3; }
echo "st11nd2: st11k_nd2 on top of the stack (arm against base): $(python3 runs/pairtest.py look $B $T 5790 1 1)"
echo "st11nd2 end $(date +%H:%M)"

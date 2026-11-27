#!/bin/bash
# architecture agent 2026-11-26 11:55: Lean's st13c sums1 mask (lean_exits/st13c_ss1b64). uchk2 byte check (table 4, 250 games from own23552
# seed 2 against the cached control trace), then the paired test from own23552 seed 2 (5,857 pairs) if no game leaves the control elsewhere.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM
runs/qrun.sh speed 1 6 --timed --gpu 900 --gshared f94:5800 --shared f94:6 --value 63 --est 1200 -- bash $A/uchk2.sh runs/player_st13ss1.conf 4 st13ss1 own23552 2 $M/traces/base/c_a81d905e0877_own23552_5857_2 250 > $A/st13ss1_chk.txt 2>&1
cat $A/st13ss1_chk.txt | grep "uchk" | cut -c1-250
grep -q "uchk: 250 games: .* 0 otherwise" $A/st13ss1_chk.txt || { echo "st13ss1: byte check did not pass cleanly, no paired test $(date +%H:%M)"; exit 3; }
bash $A/pairretry.sh st13ss1_own23552_2 runs/player_st13ss1.conf 5857 2 $M/pools/own/own23552.bin --looks 4 --name st13ss1_own23552_2 --ram 5.4 --gpu 900 --value 63 --kind speed

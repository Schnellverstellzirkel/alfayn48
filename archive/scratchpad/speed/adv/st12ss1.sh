#!/bin/bash
# architecture agent 2026-11-26 13:55: Lean's st12i sums1 mask (lean_exits/st12i_ss1b64). uchk2 byte check (table 5, 250 games from own26880
# seed 1 against the cached control trace), then the paired test from own26880 seed 1 (5,790 pairs) if no game leaves the control elsewhere.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM
runs/qrun.sh speed 1 6 --timed --gpu 900 --gshared f94:5800 --shared f94:6 --value 64 --est 1200 -- bash $A/uchk2.sh runs/player_st12ss1.conf 5 st12ss1 own26880 1 $M/traces/base/c_a81d905e0877_own26880_5790_1 250 > $A/st12ss1_chk.txt 2>&1
cat $A/st12ss1_chk.txt | grep "uchk" | cut -c1-250
grep -q "uchk: 250 games: .* 0 otherwise" $A/st12ss1_chk.txt || { echo "st12ss1: byte check did not pass cleanly, no paired test $(date +%H:%M)"; exit 3; }
bash $A/pairretry.sh st12ss1_own26880_1 runs/player_st12ss1.conf 5790 1 $M/pools/own/own26880.bin --looks 4 --name st12ss1_own26880_1 --ram 6 --gpu 900 --value 64 --kind speed

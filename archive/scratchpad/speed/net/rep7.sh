#!/bin/bash
# rep7.sh (architecture agent, 2026-11-24): the 500-game crash of luck_lev7 at LEV 984, then 512 alone (dedup off: 448+16+8 = 472), with the server error printed
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN; P=$M/pools/own/split28672.bin
for lev in 984 472; do env G2048_LEV=$lev RUST_BACKTRACE=1 PLAYER_BIN=$N/luck_lev7b bash runs/player.sh 500 51 $N/rep7_$lev.out $P > /dev/null 2>&1; echo "lev $lev"; grep -v "warning\|\^\|Remark\|pragma\|^k.cu\|^\s*$\|float best" $N/rep7_$lev.log | tail -4 | cut -c1-300; cmp -s $N/pf1_A.out $N/rep7_$lev.out && echo "$lev same bytes as pf1_A"; done

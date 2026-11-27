#!/bin/bash
# architecture agent 2026-11-26: byte checks of luck_v37c (G2048_UMALT=I:DIR:wide|rest|all; repo luck.rs d9018da1)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; B=$A/luck_v37c; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT
PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k37_off.out "" > /dev/null; cmp $A/k_live_v26.out $A/k37_off.out && echo "chk37: off, the same out as luck_v26"
G2048_UMALT=5:$M/blkz/st12i:rest PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k37_self.out "" > /dev/null; cmp $A/k_live_v26.out $A/k37_self.out && echo "chk37: UMALT with the live st12i itself (rest), the same out as luck_v26"
G2048_UMALT=5:$M/lean_exits/st12i_c0.99:all PLAYER_BIN=$B bash runs/player.sh 250 1 $A/k37_all.out $M/pools/own/own26880.bin --first 0 > /dev/null; cmp $A/st12c/arm.out $A/k37_all.out && echo "chk37: UMALT c0.99 all, the same out as the st12i_c0.99 arm conf (250 games own26880)"
echo "chk37 end $(date +%H:%M)"

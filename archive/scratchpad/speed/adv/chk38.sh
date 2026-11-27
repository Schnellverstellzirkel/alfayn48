#!/bin/bash
# architecture agent 2026-11-26: byte checks of luck_v38c (repo luck.rs de49b62f: tech A's G2048_ENVUM plus patch_envms.py, the veto asks
# uadv so it runs with G2048_MSTORE), 64 games from empty seed 81 each
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; B=$A/luck_v38c; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_ENVUMT
PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k38_off.out "" > /dev/null; cmp $A/k_live_v26.out $A/k38_off.out && echo "chk38: live conf, ENVUM off: the same out as luck_v26"
G2048_ENVUM=1 PLAYER_BIN=$M/techA/luck_ev2 bash runs/player.sh 64 81 $A/k38_ev2.out "" > /dev/null; G2048_ENVUM=1 PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k38_on.out "" > /dev/null
cmp $A/k38_ev2.out $A/k38_on.out && echo "chk38: live conf, ENVUM=1: the same out as tech A's luck_ev2"; grep -h "G2048_ENVUM:" $A/k38_ev2.log $A/k38_on.log | cut -c1-160
cmp -s $A/k_live_v26.out $A/k38_on.out || echo "chk38: (ENVUM=1 changes the out against the live bytes, as it should)"
PLAYER_CONF=runs/player_u8cd.conf bash runs/player.sh 64 81 $A/k38_u8_v32.out "" > /dev/null; PLAYER_CONF=runs/player_u8cd.conf PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k38_u8.out "" > /dev/null
cmp $A/k38_u8_v32.out $A/k38_u8.out && echo "chk38: player_u8cd.conf, ENVUM off: the same out as luck_v32"
PLAYER_CONF=runs/player_stack1.conf bash runs/player.sh 64 81 $A/k38_stack.out "" > /dev/null; grep -h "G2048_ENVUM:\|^32768" $A/k38_stack.log | cut -c1-160
echo "chk38 end $(date +%H:%M)"

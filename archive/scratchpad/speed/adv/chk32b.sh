#!/bin/bash
# architecture agent 2026-11-25: the two-store part of chk32 (killed at its 3 GB cap at 15:20): luck_v32c against luck_cs13 with both mask stores, 64 games
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP
for arm in cs13 v32; do B=$A/luck_cs13; [ $arm = v32 ] && B=$A/luck_v32c
  G2048_MSTORE=$A/u8m_Call.cs:1,$A/u6m_9999.cs:3 PLAYER_BIN=$B runs/player.sh 64 81 $A/k32_two_$arm.out "" | tail -1; done
cmp $A/k32_two_cs13.out $A/k32_two_v32.out && echo "two stores: same bytes as the crate luck_cs13"
echo "chk32 two end $(date +%H:%M)"

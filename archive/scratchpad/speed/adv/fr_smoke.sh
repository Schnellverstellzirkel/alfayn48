#!/bin/bash
# architecture agent 2026-11-25: luck_cs6 (G2048_CSFRINGE) smoke: without the fringe, mask 1 = luck_v27c's bytes; with a stand-in fringe, check mode = flag off
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; B=$A/luck_cs6
G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSMASK=1 PLAYER_BIN=$B runs/player.sh 2353 76 $A/fs_m1_76.txt $P | tail -1
cmp $A/pe_u16_76.txt $A/fs_m1_76.txt && echo "no fringe: same bytes as luck_v27c"
G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/a_u16.cs G2048_CSMASK=1 G2048_CSCHECK=1 PLAYER_BIN=$B runs/player.sh 1000 73 $A/fs_chk.txt $P | tail -1
cmp $A/rc_off.txt $A/fs_chk.txt && echo "stand-in fringe, check mode: same bytes as flag off"; grep -h "G2048_CSFRINGE\|G2048_CSMASK check" $A/fs_chk.log | cut -c1-400
echo "fr_smoke end $(date +%H:%M)"

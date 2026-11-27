#!/bin/bash
# architecture agent 2026-11-25: G2048_CSMASK=3 (u16 afterstate grid) on luck_cs9, e_u16 answers, f_u16 values only: fidelity (check mode) on the
# 1,000 games, then play mode on the same games compared byte for byte with flag off
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; B=$A/luck_cs9; E="G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=3"
env $E G2048_CSCHECK=1 G2048_CSDUMP=1 PLAYER_BIN=$B runs/player.sh 1000 73 $A/m3_chk.txt $P | tail -1
cmp $A/rc_off.txt $A/m3_chk.txt && echo "mask 3 check: same bytes as flag off"; grep -h "G2048_CSMASK check" $A/m3_chk.log | cut -c1-500
grep "^csmdump" $A/m3_chk.log | head -12 | cut -c1-260
env $E PLAYER_BIN=$B runs/player.sh 1000 73 $A/m3_play.txt $P | tail -1
cmp $A/rc_off.txt $A/m3_play.txt && echo "mask 3 PLAY: same bytes as flag off (uni8q) on 1,000 games"; grep -h "G2048_CHAINSTORE mask" $A/m3_play.log | cut -c1-300
echo "mask3 end $(date +%H:%M)"

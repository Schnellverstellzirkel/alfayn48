#!/bin/bash
# architecture agent 2026-11-25: the live-conf arm runs/player_u8cd.conf from empty, seed 20261125, 250-game chunks given;
# its out against the live conf (id_u_cK.out) and against the cdrun play arm (cd_play_cK.out, luck_cs14 with the same store)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN G2048_MSTORE G2048_MSCHECK G2048_MSMISS
for k in "$@"; do t1=$(date +%s)
  PLAYER_CONF=runs/player_u8cd.conf runs/player.sh 250 20261125 $A/u8_c$k.out "" --first $k > /dev/null || { echo "u8cd chunk $k FAILED"; tail -3 $A/u8_c$k.log; exit 3; }
  echo "u8cd chunk $k: $(( $(date +%s) - t1 )) s, $(diff $A/id_u_c$k.out $A/u8_c$k.out | grep -c '^<') of 250 lines differ from the live conf, $(cmp -s $A/cd_play_c$k.out $A/u8_c$k.out && echo same bytes as cdrun play || echo NOT the same bytes as cdrun play) | $(grep -h 'luck | memory' $A/u8_c$k.log | cut -c15-70)"; done
echo "u8cd end $(date +%H:%M)"

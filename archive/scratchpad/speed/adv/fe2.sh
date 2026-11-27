#!/bin/bash
# architecture agent 2026-11-25: both mask stores from empty (uni8q's whole stage at table 1, uni6x at table 3), live conf, luck_cs13,
# seed 20261125 in 250-game chunks with --first, each chunk compared with the uni8q arm's chunk of this morning (id_u_cK.out = flag off).
# fe2.sh NAME MODE U8 CHUNK...: MODE chk (tables played, stores compared) or play
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; name=$1; mode=$2; u8=$3; shift 3
if [ "$name" = off64 ]; then PLAYER_BIN=$A/luck_cs13 runs/player.sh 64 81 $A/fe_off64.out "" > /dev/null; cmp $A/k_live_v26.out $A/fe_off64.out && echo "flag off: same bytes as luck_v26"; exit; fi
export G2048_MSTORE=$A/u8m_$u8.cs:1,$A/u6m_9999.cs:3; [ $mode = chk ] && export G2048_MSCHECK=1
for k in "$@"; do t1=$(date +%s)
  PLAYER_BIN=$A/luck_cs13 runs/player.sh 250 20261125 $A/fe_${name}_c$k.out "" --first $k > /dev/null || { echo "$name chunk $k FAILED"; tail -3 $A/fe_${name}_c$k.log; exit 3; }
  echo "$name chunk $k: $(( $(date +%s) - t1 )) s, $(diff $A/id_u_c$k.out $A/fe_${name}_c$k.out | grep -c '^<') of 250 lines differ from uni8q + uni6x | $(grep -h 'luck | memory' $A/fe_${name}_c$k.log | cut -c15-70)"
  [ $mode = chk ] && grep -h "G2048_MSTORE table" $A/fe_${name}_c$k.log | cut -c1-330; done
echo "$name end $(date +%H:%M)"

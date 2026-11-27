#!/bin/bash
# architecture agent 2026-11-24: byte check of the v26 candidate (repo luck: G2048_CHAINSTORE advisor off, clean exit of a client
# ) against luck_v26: 64 games from empty under the live conf, under
# player_f512.conf with a trace, and under player_f512l0.conf (LEV 0)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; N=${1:-64}
for cf in live f512 f512l0; do C=runs/player.conf; [ $cf != live ] && C=runs/sched/player_$cf.conf; TR=""
  for arm in v26 v31; do B=$M/bin/luck_v26; [ $arm = v31 ] && B=$A/luck_v31c; [ $cf = f512 ] && TR="--trace $A/k_${cf}_$arm.tr --tracex"
    PLAYER_CONF=$C PLAYER_BIN=$B bash runs/player.sh $N 81 $A/k_${cf}_$arm.out "" $TR | tail -1; done
  cmp $A/k_${cf}_v26.out $A/k_${cf}_v31.out && echo "$cf: same out"; [ $cf = f512 ] && cmp $A/k_f512_v26.tr $A/k_f512_v31.tr && echo "$cf: same trace"; done
rm -f "${A:?}/k_f512_v26.tr" "${A:?}/k_f512_v31.tr"
G2048_MSTORE=$A/msd.cs:3 PLAYER_BIN=$A/luck_v31c runs/player.sh 64 81 $A/k31_ms.out "" | tail -1
cmp $A/ms_off.out $A/k31_ms.out && echo "mask store play (dumped uni6x masks): same bytes as uni6x"
echo "chk31 end $(date +%H:%M)"

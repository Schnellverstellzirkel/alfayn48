#!/bin/bash
# architecture agent 2026-11-24: byte check of the v26 candidate (repo luck: G2048_CHAINSTORE advisor off, clean exit of a client
# whose card thread ends, allocations that wait for room) against luck_v25: 64 games from empty under the live conf, under
# player_f512.conf with a trace, and under player_f512l0.conf (LEV 0)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; N=${1:-64}
for cf in live f512 f512l0; do C=runs/player.conf; [ $cf != live ] && C=runs/sched/player_$cf.conf; TR=""
  for arm in v25 v26; do B=$M/bin/luck_v25; [ $arm = v26 ] && B=$A/luck_v26c; [ $cf = f512 ] && TR="--trace $A/k_${cf}_$arm.tr --tracex"
    PLAYER_CONF=$C PLAYER_BIN=$B bash runs/player.sh $N 81 $A/k_${cf}_$arm.out "" $TR | tail -1; done
  cmp $A/k_${cf}_v25.out $A/k_${cf}_v26.out && echo "$cf: same out"; [ $cf = f512 ] && cmp $A/k_f512_v25.tr $A/k_f512_v26.tr && echo "$cf: same trace"; done
rm -f "${A:?}/k_f512_v25.tr" "${A:?}/k_f512_v26.tr"

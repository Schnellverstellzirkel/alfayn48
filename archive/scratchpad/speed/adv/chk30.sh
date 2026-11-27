#!/bin/bash
# architecture agent 2026-11-24: byte check of the v26 candidate (repo luck: G2048_CHAINSTORE advisor off, clean exit of a client
# ) against luck_v26: 64 games from empty under the live conf, under
# player_f512.conf with a trace, and under player_f512l0.conf (LEV 0)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; N=${1:-64}
for cf in live f512 f512l0; do C=runs/player.conf; [ $cf != live ] && C=runs/sched/player_$cf.conf; TR=""
  for arm in v26 v30; do B=$M/bin/luck_v26; [ $arm = v30 ] && B=$A/luck_v30c; [ $cf = f512 ] && TR="--trace $A/k_${cf}_$arm.tr --tracex"
    PLAYER_CONF=$C PLAYER_BIN=$B bash runs/player.sh $N 81 $A/k_${cf}_$arm.out "" $TR | tail -1; done
  cmp $A/k_${cf}_v26.out $A/k_${cf}_v30.out && echo "$cf: same out"; [ $cf = f512 ] && cmp $A/k_f512_v26.tr $A/k_f512_v30.tr && echo "$cf: same trace"; done
rm -f "${A:?}/k_f512_v26.tr" "${A:?}/k_f512_v30.tr"
P=$M/pools/our32512.bin
PLAYER_DROP=uni8q G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=3 G2048_CSALONE=1 G2048_CSEPS=0.0002 PLAYER_BIN=$A/luck_v30c runs/player.sh 1000 73 $A/k30_alone.txt $P | grep -E "LEFT OUT|^32768"
echo "standalone (uni8q not loaded) against mask 3 beside uni8q, 1,000 pool games: $(diff $A/m3_play.txt $A/k30_alone.txt | grep -c '^<') lines differ"; grep -h "G2048_CHAINSTORE mask\|memory" $A/k30_alone.log | cut -c1-250
echo "chk30 end $(date +%H:%M)"

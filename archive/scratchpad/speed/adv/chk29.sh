#!/bin/bash
# architecture agent 2026-11-24: byte check of the v26 candidate (repo luck: G2048_CHAINSTORE advisor off, clean exit of a client
# ) against luck_v26: 64 games from empty under the live conf, under
# player_f512.conf with a trace, and under player_f512l0.conf (LEV 0)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; N=${1:-64}
for cf in live f512 f512l0; do C=runs/player.conf; [ $cf != live ] && C=runs/sched/player_$cf.conf; TR=""
  for arm in v26 v29; do B=$M/bin/luck_v26; [ $arm = v29 ] && B=$A/luck_v29c; [ $cf = f512 ] && TR="--trace $A/k_${cf}_$arm.tr --tracex"
    PLAYER_CONF=$C PLAYER_BIN=$B bash runs/player.sh $N 81 $A/k_${cf}_$arm.out "" $TR | tail -1; done
  cmp $A/k_${cf}_v26.out $A/k_${cf}_v29.out && echo "$cf: same out"; [ $cf = f512 ] && cmp $A/k_f512_v26.tr $A/k_f512_v29.tr && echo "$cf: same trace"; done
rm -f "${A:?}/k_f512_v26.tr" "${A:?}/k_f512_v29.tr"
P=$M/pools/our32512.bin
G2048_CHAINSTORE=$A/a_u12.cs:1 PLAYER_BIN=$A/luck_v29c runs/player.sh 2353 76 $A/k27_u12_76.txt $P | tail -1
cmp $A/pr_u12_76.txt $A/k27_u12_76.txt && echo "argmax store play: same bytes as luck_cs3"
G2048_CHAINSTORE=$A/a_u16.cs:1 G2048_CSMASK=1 PLAYER_BIN=$A/luck_v29c runs/player.sh 2353 76 $A/k27_m1_76.txt $P | tail -1
cmp $A/pm_u16_76.txt $A/k27_m1_76.txt && echo "mask 1 store play: same bytes as luck_cs4"
$A/chainstore_v29c build $A/k27_u16.cs "$A/akeep_L{L}.bin" "$A/none_{L}.bin" --code u16 --d 8 | tail -1 | cut -c1-120
cmp $A/a_u16.cs $A/k27_u16.cs && echo "repo chainstore: the same store file"; rm -f "${A:?}/k27_u16.cs"
G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=1 PLAYER_BIN=$A/luck_v29c runs/player.sh 2353 76 $A/k28_fr_76.txt $P | tail -1
cmp $A/pf_u16_76.txt $A/k28_fr_76.txt && echo "mask 1 with the fringe: same bytes as luck_cs6"
G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=3 PLAYER_BIN=$A/luck_v29c runs/player.sh 2353 76 $A/k29_m3_76.txt $P | tail -1
cmp $A/p3_76.txt $A/k29_m3_76.txt && echo "mask 3 with the fringe: same bytes as luck_cs9"
echo "chk29 end $(date +%H:%M)"

#!/bin/bash
# architecture agent 2026-11-25: byte check of the v26 candidate (repo luck: G2048_CHAINSTORE advisor off, clean exit of a client
# ) against luck_v26: 64 games from empty under the live conf, under
# player_f512.conf with a trace, and under player_f512l0.conf (LEV 0)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; N=${1:-64}
for cf in live f512 f512l0; do C=runs/player.conf; [ $cf != live ] && C=runs/sched/player_$cf.conf; TR=""
  for arm in v26 v33; do B=$M/bin/luck_v26; [ $arm = v33 ] && B=$A/luck_v33c; [ $cf = f512 ] && TR="--trace $A/k_${cf}_$arm.tr --tracex"
    PLAYER_CONF=$C PLAYER_BIN=$B bash runs/player.sh $N 81 $A/k_${cf}_$arm.out "" $TR | tail -1; done
  cmp $A/k_${cf}_v26.out $A/k_${cf}_v33.out && echo "$cf: same out"; [ $cf = f512 ] && cmp $A/k_f512_v26.tr $A/k_f512_v33.tr && echo "$cf: same trace"; done
rm -f "${A:?}/k_f512_v26.tr" "${A:?}/k_f512_v33.tr"
G2048_MSTORE=$A/msd.cs:3 PLAYER_BIN=$A/luck_v33c runs/player.sh 64 81 $A/k33_ms.out "" | tail -1
cmp $A/ms_off.out $A/k33_ms.out && echo "mask store play (dumped uni6x masks): same bytes as uni6x"
echo "chk33 end $(date +%H:%M)"
for arm in v33; do B=$A/luck_v33c
  G2048_MSTORE=$A/u8m_Call.cs:1,$A/u6m_9999.cs:3 PLAYER_BIN=$B runs/player.sh 64 81 $A/k33_two_$arm.out "" | tail -1; done
cmp $A/k32_two_cs13.out $A/k33_two_v33.out && echo "two stores: same bytes as luck_cs13 (k32_two_cs13.out)"
echo "chk33 two end $(date +%H:%M)"
G2048_MSTORE=$A/u8m_Call.cs:1 G2048_BLIST=3 PLAYER_BIN=$A/luck_v33c runs/player.sh 600 20261125 $A/k33_bl600.out $A/bl600.bin > /dev/null
grep '^blist' $A/k33_bl600.log | sort -k2,2n > $A/k33_bl600.txt; echo "bl600 with luck_v33c: $(wc -l < $A/k33_bl600.txt) lines, $(awk '$4==9' $A/k33_bl600.txt | wc -l) without a move; equal to luck_cs15 on $(join -1 2 -2 2 <(sort -k2,2 $A/bl600_got.txt) <(sort -k2,2 $A/k33_bl600.txt) | awk '$3==$10 && $4==$11 && $5==$12 && $6==$13 && $7==$14 && $8==$15' | wc -l) of the 597 lines"
echo "chk33 blist end $(date +%H:%M)"

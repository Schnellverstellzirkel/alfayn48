#!/bin/bash
# mlpair.sh UNTIL_EPOCH (architecture agent, 2026-11-22): paired tests of G2048_MAXLAM (THEORY 9.63: a max node inside the search
# backs up best - L (best - mean of its moves' values)) on the live player of 14:37 (player_live5.conf, luck_v22u's play),
# binary luck_maxlam for every arm, DEADK off. Arms: base, l03, l1, l02, l05, l15 (L = 0.03, 0.1, 0.02, 0.05, 0.15).
# Pools: pool_start.bin (500 games a seed, seeds 34001 on) and entry_28672 (1,000 games a seed, seeds 140 on).
# Fixed reading points, each read once: R1 = 2 seeds from empty + 1 seed at 28672 for every arm; R2 = 8 seeds from empty.
# First a card check: 30 games of entry_28672 seed 41 at L = 0.1 against the CPU stand-in's bytes (ml_fake.out of mlchk.sh).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P28=$M/pools/entry_28672.bin; P0=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live5.conf PLAYER_BIN=$N/luck_maxlam2
exec 9> $N/mlpair.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
if [ ! -s $N/ml_card.out ]; then G2048_MAXLAM=0.1 bash runs/player.sh 30 41 $N/ml_card.out $P28 > /dev/null 2>&1
  cmp -s $N/ml_card.out $N/ml_fake.out && echo "card check: L=0.1 on the card (luck_maxlam2), same bytes as luck_maxlam's stand-in" || { echo "card check: DIFFERENT from the stand-in, no pairs"; exit 1; }; fi
# 16:12 (THEORY 9.65): arm m24 = L 0.1 only at max nodes with 2 or 4 legal moves (G2048_MAXLAMLM=2,4). Its three-way check runs here.
M24=1; if [ ! -s $N/ml_card24.out ]; then export G2048_MAXLAM=0.1 G2048_MAXLAMLM=2,4
  G2048_FAKEGPU=1 bash runs/player.sh 30 41 $N/ml_fake24.out $P28 > /dev/null 2>&1; PLAYER_FLIGHT=0 bash runs/player.sh 30 41 $N/ml_cpu24.out $P28 > /dev/null 2>&1
  bash runs/player.sh 30 41 $N/ml_card24.out.part $P28 > /dev/null 2>&1; unset G2048_MAXLAM G2048_MAXLAMLM
  if cmp -s $N/ml_fake24.out $N/ml_cpu24.out && cmp -s $N/ml_fake24.out $N/ml_card24.out.part; then mv $N/ml_card24.out.part $N/ml_card24.out; echo "check m24: stand-in, CPU path and card same bytes; $(cmp -s $N/ml_fake24.out $N/ml_fake.out && echo same as L=0.1 everywhere || echo differs from L=0.1 everywhere)"
  else M24=0; echo "check m24: DIFFERENT (stand-in/CPU $(cmp -s $N/ml_fake24.out $N/ml_cpu24.out && echo same || echo differ), card $(cmp -s $N/ml_fake24.out $N/ml_card24.out.part && echo same || echo differs)), arm m24 left out"; fi; fi
run() { local out=$1 pool=$2 seed=$3 games=$4 arm=$5 need=$6; [ -s $out ] && return 0; [ $(left) -lt $need ] && return 1
  unset G2048_MAXLAM G2048_MAXLAMLM G2048_DEADK G2048_DEADV
  case $arm in l02) export G2048_MAXLAM=0.02;; l03) export G2048_MAXLAM=0.03;; l05) export G2048_MAXLAM=0.05;; l1) export G2048_MAXLAM=0.1;; l15) export G2048_MAXLAM=0.15;; m24) export G2048_MAXLAM=0.1 G2048_MAXLAMLM=2,4;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh $games $seed $out.part $pool > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq $games ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
ARMS="base l03 l1 m24 l02 l05 l15"; [ $M24 = 1 ] || ARMS="base l03 l1 l02 l05 l15"   # 15:08 (THEORY 9.64: best L about the leaf noise, so small arms first)
go() { for k in 1 2; do for arm in $ARMS; do run $N/mle_${arm}_$((34000 + k)).out $P0 $((34000 + k)) 500 $arm 800 || return 1; done; done
  for arm in $ARMS; do run $N/mlm_${arm}_140.out $P28 140 1000 $arm 450 || return 1; done
  echo "R1 reached at $(date +%H:%M)"; [ -e $N/mlpair.r1 ] || { touch $N/mlpair.r1; report; }
  for k in 3 4 5 6 7 8; do for arm in $ARMS; do run $N/mle_${arm}_$((34000 + k)).out $P0 $((34000 + k)) 500 $arm 800 || return 1; done; done
  echo "R2 reached at $(date +%H:%M)"; [ -e $N/mlpair.r2 ] || { touch $N/mlpair.r2; report; }; }
pairs() { local pre=$1 arm=$2 a="" b=""; for f in $N/${pre}_${arm}_*.out; do [ -e "$f" ] || continue; s=${f##*_}; s=${s%.out}; [ -s $N/${pre}_base_$s.out ] && { a="$a $N/${pre}_base_$s.out"; b="$b $f"; }; done
  [ -n "$a" ] && python3 runs/luckfit.py $a --pair $b --both 2>&1 | tail -3; }
report() { for p in mle mlm; do for arm in l03 l1 m24 l02 l05 l15; do echo "== $p: base against $arm"; pairs $p $arm; python3 $N/stageout.py $p $arm; done; done; }
go; echo "slot exit $(date +%H:%M)"

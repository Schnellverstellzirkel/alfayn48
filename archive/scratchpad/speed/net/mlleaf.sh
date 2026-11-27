#!/bin/bash
# mlleaf.sh UNTIL_EPOCH (architecture agent, 2026-11-22 20:55): the concave leaf map (THEORY 9.70-9.71) gated like g1h, on luck_leafa
# (crate17): u = C expm1(a v/C)/expm1(a) at every leaf with tile sum 32512 or more, C = the 95% quantile of f94's 5-ply value on 394
# leaf-pool boards of 32512-32767 (file leafc.txt). Arms la4 (a = -4) and la1 (a = -1) from entry_28672 seeds 140-143 against the base
# files of R2a (mlm_base_14x, luck_v22u's bytes). Fixed read, once: 4,000 pairs each, with stage tables, and beside g1h's +0.61.
# 23:55 (after R2b): also g2h and g05h = the g1h gate at L 0.2 and 0.05 (luck_maxlam3, checked in mlpair2.sh), to find where L stops gaining.
# Checks first: luck_leafa with no setting = luck_v22u's stand-in bytes (ml_ref0.out); la4 stand-in = CPU path = card (30 games, seed 41).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P28=$M/pools/entry_28672.bin
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live5.conf PLAYER_BIN=$N/luck_leafa
exec 9> $N/mlpair.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
[ -s $N/leafc.txt ] || { echo "no leafc.txt, no arms"; exit 1; }; C=$(cat $N/leafc.txt); echo "C = $C"
left() { echo $(( END - $(date +%s) )); }
if [ ! -s $N/la_card4.out ]; then
  G2048_FAKEGPU=1 bash runs/player.sh 30 41 $N/la_off.out $P28 > /dev/null 2>&1
  cmp -s $N/la_off.out $N/ml_ref0.out && echo "check: luck_leafa with no setting, luck_v22u's bytes" || { echo "check: luck_leafa off DIFFERENT from luck_v22u, no arms"; exit 1; }
  export G2048_LEAFA=-4 G2048_LEAFC=$C G2048_LEAFLO=32512
  G2048_FAKEGPU=1 bash runs/player.sh 30 41 $N/la_fake4.out $P28 > /dev/null 2>&1; PLAYER_FLIGHT=0 bash runs/player.sh 30 41 $N/la_cpu4.out $P28 > /dev/null 2>&1
  bash runs/player.sh 30 41 $N/la_card4.out.part $P28 > /dev/null 2>&1; unset G2048_LEAFA G2048_LEAFC G2048_LEAFLO
  if cmp -s $N/la_fake4.out $N/la_cpu4.out && cmp -s $N/la_fake4.out $N/la_card4.out.part; then mv $N/la_card4.out.part $N/la_card4.out
    echo "check la4: stand-in, CPU path and card same bytes; $(cmp -s $N/la_fake4.out $N/la_off.out && echo same as base on these 30 games || echo differs from base on these 30 games)"
  else echo "check la4: DIFFERENT (stand-in/CPU $(cmp -s $N/la_fake4.out $N/la_cpu4.out && echo same || echo differ), card $(cmp -s $N/la_fake4.out $N/la_card4.out.part && echo same || echo differs)), no arms"; exit 1; fi; fi
run() { local out=$1 pool=$2 seed=$3 games=$4 arm=$5 need=$6; [ -s $out ] && return 0; [ $(left) -lt $need ] && return 1
  unset G2048_LEAFA G2048_LEAFC G2048_LEAFLO G2048_MAXLAM G2048_MAXLAMLO; export PLAYER_BIN=$N/luck_leafa
  case $arm in base) export PLAYER_BIN=$N/luck_maxlam2;; la4) export G2048_LEAFA=-4 G2048_LEAFC=$C G2048_LEAFLO=32512;; la1) export G2048_LEAFA=-1 G2048_LEAFC=$C G2048_LEAFLO=32512;;
    g2h) export PLAYER_BIN=$N/luck_maxlam3 G2048_MAXLAM=0.2 G2048_MAXLAMLO=32512;; g05h) export PLAYER_BIN=$N/luck_maxlam3 G2048_MAXLAM=0.05 G2048_MAXLAMLO=32512;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh $games $seed $out.part $pool > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq $games ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
pairs() { local pre=$1 arm=$2 a="" b=""; for f in $N/${pre}_${arm}_*.out; do [ -e "$f" ] || continue; s=${f##*_}; s=${s%.out}; [ -s $N/${pre}_base_$s.out ] && { a="$a $N/${pre}_base_$s.out"; b="$b $f"; }; done
  [ -n "$a" ] && python3 runs/luckfit.py $a --pair $b --both 2>&1 | tail -3; }
go() { for s in 140 141 142 143; do for arm in base la4 la1 g2h g05h; do run $N/mlm_${arm}_$s.out $P28 $s 1000 $arm 450 || return 1; done; done
  echo "leaf read reached at $(date +%H:%M)"; [ -e $N/mlleaf.r ] || { touch $N/mlleaf.r; for arm in la4 la1 g2h g05h g1h; do echo "== mlm: base against $arm"; pairs mlm $arm; python3 $N/stageout.py mlm $arm; done; }; }
go; echo "slot exit $(date +%H:%M)"

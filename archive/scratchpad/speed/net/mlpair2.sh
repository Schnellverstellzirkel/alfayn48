#!/bin/bash
# mlpair2.sh UNTIL_EPOCH (architecture agent, 2026-11-22 19:40): MAXLAM after R1 (SPEED.md 19:40). Live player of 14:37 (player_live5.conf).
# Gated arms on luck_maxlam3 (G2048_MAXLAMLO: the shrink only at max nodes with tile sum S or more), L = 0.1:
#   g1m (S = 30720), g1h (S = 32512), from entry_28672 (1,000 games a seed, seeds 140 to 143; play from empty is base play until 30720).
# Ungated small arms on luck_maxlam2 continue to R2 from empty: l02, l03 (pool_start, seeds 34003 to 34008; 34001-34002 from R1).
# Fixed reads, each once: R2a = 4,000 pairs at 28672 for g1m and g1h; R2b = 4,000 pairs from empty for l02 and l03.
# First a three-way check of g1m (stand-in, CPU path, card; 30 games of entry_28672 seed 41).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P28=$M/pools/entry_28672.bin; P0=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live5.conf
exec 9> $N/mlpair.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
if [ ! -s $N/ml_cardg.out ]; then export PLAYER_BIN=$N/luck_maxlam3 G2048_MAXLAM=0.1 G2048_MAXLAMLO=30720
  G2048_FAKEGPU=1 bash runs/player.sh 30 41 $N/ml_fakeg.out $P28 > /dev/null 2>&1; PLAYER_FLIGHT=0 bash runs/player.sh 30 41 $N/ml_cpug.out $P28 > /dev/null 2>&1
  bash runs/player.sh 30 41 $N/ml_cardg.out.part $P28 > /dev/null 2>&1; unset G2048_MAXLAM G2048_MAXLAMLO
  if cmp -s $N/ml_fakeg.out $N/ml_cpug.out && cmp -s $N/ml_fakeg.out $N/ml_cardg.out.part; then mv $N/ml_cardg.out.part $N/ml_cardg.out
    echo "check g1m: stand-in, CPU path and card same bytes; $(cmp -s $N/ml_fakeg.out $N/ml_ref0.out && echo same as base on these 30 games || echo differs from base on these 30 games)"
  else echo "check g1m: DIFFERENT (stand-in/CPU $(cmp -s $N/ml_fakeg.out $N/ml_cpug.out && echo same || echo differ), card $(cmp -s $N/ml_fakeg.out $N/ml_cardg.out.part && echo same || echo differs)), no gated arms"; GATED=0; fi; fi
GATED=${GATED:-1}
run() { local out=$1 pool=$2 seed=$3 games=$4 arm=$5 need=$6; [ -s $out ] && return 0; [ $(left) -lt $need ] && return 1
  unset G2048_MAXLAM G2048_MAXLAMLM G2048_MAXLAMLO G2048_DEADK G2048_DEADV; export PLAYER_BIN=$N/luck_maxlam2
  case $arm in l02) export G2048_MAXLAM=0.02;; l03) export G2048_MAXLAM=0.03;;
    g1m) export PLAYER_BIN=$N/luck_maxlam3 G2048_MAXLAM=0.1 G2048_MAXLAMLO=30720;; g1h) export PLAYER_BIN=$N/luck_maxlam3 G2048_MAXLAM=0.1 G2048_MAXLAMLO=32512;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh $games $seed $out.part $pool > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq $games ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
pairs() { local pre=$1 arm=$2 a="" b=""; for f in $N/${pre}_${arm}_*.out; do [ -e "$f" ] || continue; s=${f##*_}; s=${s%.out}; [ -s $N/${pre}_base_$s.out ] && { a="$a $N/${pre}_base_$s.out"; b="$b $f"; }; done
  [ -n "$a" ] && python3 runs/luckfit.py $a --pair $b --both 2>&1 | tail -3; }
go() { if [ $GATED = 1 ]; then for s in 140 141 142 143; do for arm in base g1m g1h; do run $N/mlm_${arm}_$s.out $P28 $s 1000 $arm 450 || return 1; done; done
    echo "R2a reached at $(date +%H:%M)"; [ -e $N/mlpair.r2a ] || { touch $N/mlpair.r2a; for arm in g1m g1h; do echo "== mlm: base against $arm"; pairs mlm $arm; python3 $N/stageout.py mlm $arm; done; }; fi
  for k in 3 4 5 6 7 8; do for arm in base l02 l03; do run $N/mle_${arm}_$((34000 + k)).out $P0 $((34000 + k)) 500 $arm 800 || return 1; done; done
  echo "R2b reached at $(date +%H:%M)"; [ -e $N/mlpair.r2b ] || { touch $N/mlpair.r2b; for arm in l02 l03; do echo "== mle: base against $arm"; pairs mle $arm; python3 $N/stageout.py mle $arm; done; }; }
go; echo "slot exit $(date +%H:%M)"

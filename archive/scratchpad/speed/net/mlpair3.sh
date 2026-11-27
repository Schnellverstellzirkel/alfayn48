#!/bin/bash
# mlpair3.sh UNTIL_EPOCH (architecture agent, 2026-11-23 00:45): where L stops gaining at the 32512 gate. On the live player (player_live6.conf =
# runs/player.conf of 00:42, luck_v22g, g1h live: L 0.1 from 32512) against copies with L 0.3 (l3) and 0.5 (l5). From entry_28672, 1,000 games
# a seed, seeds 150-153. Fixed read, once: 4,000 pairs each, with stage tables.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P28=$M/pools/entry_28672.bin
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN G2048_MAXLAM G2048_MAXLAMLO
exec 9> $N/mlpair.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
run() { local out=$1 seed=$2 arm=$3; [ -s $out ] && return 0; [ $(left) -lt 450 ] && return 1
  case $arm in base) export PLAYER_CONF=$N/player_live6.conf;; l3) export PLAYER_CONF=$N/player_live6_l0.3.conf;; l5) export PLAYER_CONF=$N/player_live6_l0.5.conf;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh 1000 $seed $out.part $P28 > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq 1000 ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
pairs() { local arm=$1 a="" b=""; for f in $N/ml3_${arm}_*.out; do [ -e "$f" ] || continue; s=${f##*_}; s=${s%.out}; [ -s $N/ml3_base_$s.out ] && { a="$a $N/ml3_base_$s.out"; b="$b $f"; }; done
  [ -n "$a" ] && python3 runs/luckfit.py $a --pair $b --both 2>&1 | tail -3; }
go() { for s in 150 151 152 153; do for arm in base l3 l5; do run $N/ml3_${arm}_$s.out $s $arm || return 1; done; done
  echo "read reached at $(date +%H:%M)"; [ -e $N/mlpair3.r ] || { touch $N/mlpair3.r; for arm in l3 l5; do echo "== ml3: base (L 0.1) against $arm"; pairs $arm; python3 $N/stageout.py ml3 $arm; done; }; }
go; echo "slot exit $(date +%H:%M)"

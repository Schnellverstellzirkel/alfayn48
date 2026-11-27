#!/bin/bash
# ulpair.sh UNTIL_EPOCH (copy of upair_more.sh, ul first)
# upair_more.sh UNTIL_EPOCH (architecture agent, 2026-11-21): paired tests of G2048_UMPLY (with UMFORCED) against the pinned luck_v22p,
# whole player at rung 4 (runs/player.conf), on the card. Each slot resumes the task list and skips the outputs already made:
#   28672 pool (entry_28672, 1,000 games a seed): base, K=3 and K=4 on seeds 12 to 14; then base and K=3 on seeds 15 to 25
#   empty board (pool_start.bin, 500 games a seed): base and K=3 on seeds 31001 to 31004
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P28=$M/pools/entry_28672.bin; P0=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_frozen.conf   # frozen copy of runs/player.conf of 16:13 (coordinator)
exec 9> $N/upair_big.lock; flock -w 300 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
# task: OUT POOL SEED GAMES ARM NEEDED_SECONDS
run() { local out=$1 pool=$2 seed=$3 games=$4 arm=$5 need=$6; [ -s $out ] && return 0; [ $(left) -lt $need ] && return 1
  unset G2048_UMPLYB G2048_UMPLYNA
  case $arm in base) B=$M/bin/luck_v22p; F=0; K=;; u2) B=$N/luck_umf3; F=1; K=2;; u3) B=$N/luck_umf3; F=1; K=3;; u4) B=$N/luck_umf3; F=1; K=4;;
    # 2026-11-21 23:25 (coordinator: where does it help): K=2 below a tile sum of 32768 only; K=2 on 2 allowed moves only; on 3 only
    ub) B=$N/luck_umf4; F=1; K=2; export G2048_UMPLYB=0:32768;; u2n2) B=$N/luck_umf4; F=1; K=2; export G2048_UMPLYNA=2;; u2n3) B=$N/luck_umf4; F=1; K=2; export G2048_UMPLYNA=3;;
    # 23:35 (coordinator): K=1 below 32768 (where does the gain stop as the depth falls)
    u1b) B=$N/luck_umf4; F=1; K=1; export G2048_UMPLYB=0:32768;;
    # 02:35 (networks agent, stage reading of ub): K=2 only from 32256 to 32768
    ug) B=$N/luck_umf4; F=1; K=2; export G2048_UMPLYB=32256:32768;;
    # 04:20 (architecture agent): ug kept almost none of ub's gain from empty, and ub loses at 28672: K=2 below 28672 only
    ul) B=$N/luck_umf4; F=1; K=2; export G2048_UMPLYB=0:28672;; esac
  local t0=$(date +%s); if [ -n "$K" ]; then export G2048_UMPLY=$K; else unset G2048_UMPLY; fi
  G2048_UMFORCED=$F PLAYER_BIN=$B timeout $(( $(left) - 5 )) bash runs/player.sh $games $seed $out.part $pool > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq $games ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
# ulpair.sh (04:50, scheduling agent): the same task list with ul (K=2 below 28672) and the bases it needs first
ulfirst() { for seed in 31001 31002 31003 31004 31005 31006 31007 31008; do run $N/upe_base_$seed.out $P0 $seed 500 base 800 || return 1; run $N/upe_ul_$seed.out $P0 $seed 500 ul 800 || return 1; done; }
go() { ulfirst || return; for seed in 12 13 14; do for arm in base u3 u4; do run $N/upm_${arm}_$seed.out $P28 $seed 1000 $arm 260 || return; done; done
  for seed in 31001 31002 31003 31004; do for arm in base u3; do run $N/upe_${arm}_$seed.out $P0 $seed 500 $arm 800 || return; done; done
  # 2026-11-21 21:50 (coordinator): a K=2 arm, 2,000 pairs from empty and 2,000 at 28672, on bases already made
  for seed in 31001 31002 31003 31004; do run $N/upe_u2_$seed.out $P0 $seed 500 u2 800 || return; done
  for seed in 12 13; do run $N/upm_u2_$seed.out $P28 $seed 1000 u2 260 || return; done
  # 23:25 and 23:35: the split arms on the same bases; the candidate (K=2 below 32768, full depth from 32768) to 4,000 pairs from empty
  for seed in 31001 31002 31003 31004; do run $N/upe_ub_$seed.out $P0 $seed 500 ub 800 || return; done
  for seed in 12 13; do run $N/upm_ub_$seed.out $P28 $seed 1000 ub 260 || return; done
  for seed in 31001 31002 31003 31004; do run $N/upe_u1b_$seed.out $P0 $seed 500 u1b 800 || return; done
  for seed in 31001 31002 31003 31004; do run $N/upe_ug_$seed.out $P0 $seed 500 ug 800 || return; done
  for seed in 31001 31002 31003 31004 31005 31006 31007 31008; do run $N/upe_ul_$seed.out $P0 $seed 500 ul 800 || return; done
  for seed in 12 13; do run $N/upm_ug_$seed.out $P28 $seed 1000 ug 260 || return; done
  for seed in 31005 31006 31007 31008; do for arm in base ub ug u2 u3; do run $N/upe_${arm}_$seed.out $P0 $seed 500 $arm 800 || return; done; done
  for seed in 31001 31002 31003 31004; do for arm in u2n2 u2n3; do run $N/upe_${arm}_$seed.out $P0 $seed 500 $arm 800 || return; done; done
  for seed in 31009 31010 31011 31012; do for arm in base ub ug u3 u2; do run $N/upe_${arm}_$seed.out $P0 $seed 500 $arm 800 || return; done; done
  for seed in $(seq 15 25); do for arm in base u3 u2; do run $N/upm_${arm}_$seed.out $P28 $seed 1000 $arm 260 || return; done; done; }
go
pairs() { local pre=$1 arm=$2 a="$3" b="$4"; for f in $N/${pre}_${arm}_*.out; do [ -e "$f" ] || continue; s=${f##*_}; s=${s%.out}; [ -s $N/${pre}_base_$s.out ] && { a="$a $N/${pre}_base_$s.out"; b="$b $f"; }; done
  python3 runs/luckfit.py $a --pair $b --both 2>&1 | tail -3; }
echo "== 28672 pool, base against K=3 (seed 11 and the new seeds)"; pairs upm u3 $N/upair_base.out $N/upair_u3.out
echo "== 28672 pool, base against K=4 (seed 11 and the new seeds)"; pairs upm u4 $N/upair_base.out $N/upair_u4.out
ls $N/upe_u3_*.out > /dev/null 2>&1 && { echo "== empty board, base against K=3"; pairs upe u3 "" ""; }
ls $N/upe_u2_*.out > /dev/null 2>&1 && { echo "== empty board, base against K=2"; pairs upe u2 "" ""; }
ls $N/upm_u2_*.out > /dev/null 2>&1 && { echo "== 28672 pool, base against K=2"; pairs upm u2 "" ""; }
for x in "upe ub" "upm ub" "upe u1b" "upe u2n2" "upe u2n3"; do set -- $x; ls $N/$1_$2_*.out > /dev/null 2>&1 && { echo "== $1 base against $2"; pairs $1 $2 "" ""; }; done
python3 -I $N/bandsplit.py

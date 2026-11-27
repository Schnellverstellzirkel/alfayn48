#!/bin/bash
# mlfill.sh UNTIL_EPOCH (architecture agent, 2026-11-23, Lean 9.76 and agent A's full-board hazard): one ply more at the fill in 20480-28672.
# Live player (player_live6.conf, g1h) against fa (--plysum 20480:28672:1 on roots with 3 or 4 empty cells: the moves before the fill, 4 -> 5 plies)
# and fb (the same on roots with 0 to 2 empty cells: the move into the fill and full boards, 6/6/5 -> 7/7/6). Binary luck_fill (crate21).
# From leaf_f94_16384 (16384 arrivals), seeds 160-163, 1,000 games per seed and arm. Fixed read, once: 4,000 pairs per arm, with stage tables.
# Head: a 6-game card check of fb against the stand-in bytes of fillchk.sh; the slot stops if they differ.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P16=$M/pools/leaf_f94_16384.bin
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN G2048_MAXLAM G2048_MAXLAMLO G2048_PLYSUME
exec 9> $N/mlfill.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
if [ ! -e $N/f_fb.ok ]; then
  [ -s $N/f_fb.out ] || { echo "no stand-in bytes yet (fillchk.sh)"; exit 0; }
  PLAYER_CONF=$N/player_live6_fb.conf bash runs/player.sh 6 41 $N/f_fbc.out $P16 > /dev/null 2>&1
  cmp -s $N/f_fbc.out $N/f_fb.out && { touch $N/f_fb.ok; echo "card check: fb card = stand-in bytes ($(date +%H:%M))"; } || { echo "card check: DIFFERENT, slot stops"; exit 0; }
fi
run() { local out=$1 seed=$2 arm=$3; [ -s $out ] && return 0; [ $(left) -lt 1500 ] && return 1
  case $arm in base) export PLAYER_CONF=$N/player_live6.conf;; *) export PLAYER_CONF=$N/player_live6_$arm.conf;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh 1000 $seed $out.part $P16 > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq 1000 ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
go() { for s in 160 161 162 163; do for arm in base fa fb; do run $N/mlf_${arm}_$s.out $s $arm || return 1; done; done
  echo "read reached at $(date +%H:%M)"; [ -e $N/mlfill.r ] && return 0; touch $N/mlfill.r
  for arm in fa fb; do a=""; b=""; for s in 160 161 162 163; do a="$a $N/mlf_base_$s.out"; b="$b $N/mlf_${arm}_$s.out"; done
    echo "== mlf: base against $arm"; python3 runs/luckfit.py $a --pair $b 2>&1 | tail -2; python3 $N/stageout.py mlf $arm; done; }
go; echo "slot exit $(date +%H:%M)"

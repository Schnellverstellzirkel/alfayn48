#!/bin/bash
# mlgd.sh UNTIL_EPOCH (architecture agent, 2026-11-23): THEORY 9.73, the near-death gate. Arm gd = live g1h with the shrink only at max nodes
# whose worst legal move is below 2000 points (player_live6_gd.conf, luck_g1hd, G2048_MAXLAMD=2000), against the live player.
# From entry_28672, seeds 150-153, sharing the base files ml3_base_15x (live player_live6.conf). Fixed read, once: 4,000 pairs, with stage tables.
# Head: a 30-game card check (seed 41) against the stand-in bytes of g1hdchk.sh; the slot stops if they differ.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P28=$M/pools/entry_28672.bin
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN G2048_MAXLAM G2048_MAXLAMLO G2048_MAXLAMD
exec 9> $N/mlgd.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
if [ ! -e $N/d_2k.ok ]; then
  [ -s $N/d_2kf.out ] || { echo "no stand-in bytes yet (g1hdchk.sh)"; exit 0; }
  PLAYER_CONF=$N/player_live6_gd.conf bash runs/player.sh 30 41 $N/d_2k.out $P28 > /dev/null 2>&1
  cmp -s $N/d_2k.out $N/d_2kf.out && { touch $N/d_2k.ok; echo "card check: D 2000 card = stand-in bytes ($(date +%H:%M))"; } || { echo "card check: DIFFERENT, slot stops"; exit 0; }
fi
run() { local out=$1 seed=$2; [ -s $out ] && return 0; [ $(left) -lt 450 ] && return 1
  export PLAYER_CONF=$N/player_live6_gd.conf; local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh 1000 $seed $out.part $P28 > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq 1000 ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
go() { for s in 150 151 152 153; do run $N/ml3_gd_$s.out $s || return 1; done
  echo "read reached at $(date +%H:%M)"; [ -e $N/mlgd.r ] && return 0; touch $N/mlgd.r; a=""; b=""
  for s in 150 151 152 153; do a="$a $N/ml3_base_$s.out"; b="$b $N/ml3_gd_$s.out"; done
  echo "== ml3: base against gd"; python3 runs/luckfit.py $a --pair $b --both 2>&1 | tail -3; python3 $N/stageout.py ml3 gd
  echo "game ends that differ: $(cat $a | awk '{print $NF}' > $N/gd_a.t; cat $b | awk '{print $NF}' > $N/gd_b.t; paste -d' ' $N/gd_a.t $N/gd_b.t | awk '$1!=$2' | wc -l) of 4000"; }
go; echo "slot exit $(date +%H:%M)"

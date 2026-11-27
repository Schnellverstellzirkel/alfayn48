#!/bin/bash
# networks agent 2026-11-26: death-time head root tie-break on the 16 out-of-sample bases (live conf, seeds 30010 to 30025, 500 games each,
# none of the 400 studied games), replayed from the base trace to 16384 and live after, FLIGHT 256. Arm: --tiebreak head:700:16384:31744:100:50
# (on a search move whose afterstate has head danger >= 0.10, take a move within 700 points whose danger is at least 0.05 lower). srclog code 10
# marks a changed move; games without one must equal the base bytes.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/dth/oos
export G2048_HEADW=$S/dth/head_w.f32 PLAYER_BIN=$S/dth/luck_hd PLAYER_CONF=$S/dth/f256.conf
for s in $(seq 30010 30025); do
  T=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_500_$s
  [ -s $D/s$s.out ] && continue
  t0=$(date +%s); bash runs/player.sh 500 $s $D/s$s.part "" --first 0 --follow $T.tr:$T.out:16384 --srclog $D/s$s.src --tiebreak head:700:16384:31744:100:50 > $D/s$s.run 2>&1 && mv $D/s$s.part $D/s$s.out
  echo "seed $s $(( $(date +%s) - t0 )) s | $(grep -h 'tiebreak (all' $D/s$s.log | cut -c1-160)"; python3 $S/dth/oosread.py $D $s
done
python3 $S/dth/oosread.py $D

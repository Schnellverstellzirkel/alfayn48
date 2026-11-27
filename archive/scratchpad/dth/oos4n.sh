#!/bin/bash
# networks agent 2026-11-26 15:20: death-time head root tie-break on the stack4n base (runs/player_stack4n.conf: u8m_CD, ENVUM, dvwin;
# luck_v40 = 58771f74, which holds the head code), tech A's 16 out-of-sample bases (seeds 30010 to 30025, 500 games each), replayed from
# the base trace to 16384 and live after. One process per seed, two arms with one flight and the same seeds: C = stack4n, H = stack4n +
# --tiebreak head:700:16384:31744:100:50. Games where H's line equals C's had no changed move.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/dth/o4n
export G2048_HEADW=$S/dth/head_w.f32 PLAYER_CONF=runs/player_stack4n.conf
for s in $(seq 30010 30025); do
  T=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_500_$s
  [ -s $D/s$s.H.out ] && continue
  t0=$(date +%s); bash runs/player.sh 500 $s $D/s$s.out "" --first 0 --follow $T.tr:$T.out:16384 --arms C:0:- --arms H:0:- --armopt H:tiebreak=head:700:16384:31744:100:50 > $D/s$s.run 2>&1
  echo "seed $s $(( $(date +%s) - t0 )) s | $(grep -h 'tiebreak (all' $D/s$s.log | cut -c1-170)"; python3 $S/dth/o4nread.py $D $s
done
python3 $S/dth/o4nread.py $D

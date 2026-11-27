#!/bin/bash
# v26 trace check for basegen (scheduling agent, 2026-11-24 21:05, the coordinator chose v26): 16 games from empty, seed 9901,
# two chunks of 8 (as basegen chunks), with --trace --tracex and runs/sched/player_f512.conf, once with luck_v26 and once with
# luck_v25; out and trace must be the same bytes, and the first 10 games' out must equal the catalog base c_a81d905e0877_empty_10_9901
cd /home/amipo/workspace/Glass-of-water/g2048; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v26chk
B=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_10_9901
export PLAYER_CONF=runs/sched/player_f512.conf; unset PLAYER_DROP
for v in v26 v25; do export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_$v; k=$(python3 runs/sched/bases.py key | cut -d' ' -f1); echo "$v key $k"
  for c in 0 1; do t0=$(date +%s); bash runs/player.sh 8 9901 $T/$v.$c.out "" --first $((8 * c)) --trace $T/$v.$c.tr --tracex > $T/$v.$c.log 2>&1 || { echo "$v run $c failed"; tail -3 $T/$v.$c.log; exit 3; }; echo "$v chunk $c: $(wc -l < $T/$v.$c.out) games in $(( $(date +%s) - t0 )) s"; done
  cat $T/$v.0.out $T/$v.1.out > $T/$v.out; cat $T/$v.0.tr $T/$v.1.tr > $T/$v.tr; done
cmp $T/v26.out $T/v25.out && echo "out SAME (v26 = v25, 16 games)" || echo "out DIFFER"
cmp $T/v26.tr $T/v25.tr && echo "trace SAME (v26 = v25, 16 games)" || echo "trace DIFFER"
head -10 $T/v26.out | cmp - $B.out && echo "first 10 out SAME as the catalog base" || echo "first 10 out DIFFER from the catalog base"

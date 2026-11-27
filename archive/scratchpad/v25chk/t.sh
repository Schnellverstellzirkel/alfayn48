#!/bin/bash
# v25 trace check for basegen: 10 games from empty seed 9901 (two chunks of 5, as basegen) with luck_v25 and the live v25
# conf, out and trace against the catalog base c_a81d905e0877_empty_10_9901 (made with luck_trim2)
cd /home/amipo/workspace/Glass-of-water/g2048; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v25chk
B=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_10_9901
export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v25; unset PLAYER_DROP
grep -q "export G2048_LEV=984" runs/player.conf || { echo "conf has no LEV"; exit 2; }
for c in 0 1; do bash runs/player.sh 5 9901 $T/$c.out "" --first $((5 * c)) --trace $T/$c.tr --tracex > $T/$c.log 2>&1 || { echo "run $c failed"; tail -3 $T/$c.log; exit 3; }; done
cat $T/0.out $T/1.out | cmp - $B.out && echo "out SAME" || echo "out DIFFER"
cat $T/0.tr $T/1.tr | cmp - $B.tr && echo "trace SAME" || echo "trace DIFFER"

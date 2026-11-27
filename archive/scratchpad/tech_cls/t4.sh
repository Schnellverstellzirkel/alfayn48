#!/bin/bash
# techniques agent A, 2026-11-22: T4, survival as a near-tie breaker at 0 or 1 empty cells: --survive 6 --seps 0.05 --sgap 2000 --survemp 1
# (search-decided boards only, alternatives within 2,000 of the best score). Paired against T3's base (same entries, seed, binary; the
# base replays byte for byte under the new conf).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_cls
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_cls PLAYER_CONF=$S/tech_frozen_0113.conf
runs/player.sh 2000 31 $D/T4_arm.out $D/T3_pool.bin --pstop 3072 --survive 6 --seps 0.05 --sgap 2000 --survemp 1 > $D/T4_arm.txt 2>&1
echo "T4: $(grep -h 'survive' $D/T4_arm.log | tail -1 | cut -c1-200) | $(python3 runs/luckfit.py $D/T3_base.out --pair $D/T4_arm.out | tail -1)" > $D/T4_result.txt

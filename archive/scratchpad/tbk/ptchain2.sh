#!/bin/bash
# networks agent 2026-11-26 00:20: tie-break arms through runs/pairtest.sh inside one planner job (one arm at a time on the card),
# cached own16384 and own23552 controls (seed 1), after an identity check of the binary on the first 250 games
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; P=/mnt/steamlibrary/g2048math/pools/own; R=/mnt/steamlibrary/g2048math/pairtest
O="--looks 4 --chunk 250 --kind net --value 66"
fires() { grep -h 'tiebreak (all' $R/$1/t_c*.log | awk '{f+=$7; c+=$(NF-4)} END {if (NR) printf "%.2f flagged and %.3f changed per game (mean of %d chunks)", f/NR, c/NR, NR}'; }
bash runs/pairtest.sh $S/tbk/arm_id.conf 250 1 $P/own16384.bin $O --name tb_id16384 | tail -1
head -250 /mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_own16384_5930_1.out | cmp -s - $R/tb_id16384/treat.out && echo "identity: same bytes as the cached control" || { echo "identity: DIFFERENT bytes, arms not run"; exit 1; }
for p in own16384 own23552; do for a in S1b S2b; do
  bash runs/pairtest.sh $S/tbk/arm_$a.conf 2000 1 $P/$p.bin $O --name tb_${a}_$p | tail -1
  echo "tb_${a}_$p fires: $(fires tb_${a}_$p)"; done; done

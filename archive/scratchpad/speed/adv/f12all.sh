#!/bin/bash
# architecture agent 2026-11-25: the free12 chain on the card: f12ref.sh (994 rows), then if every count is 994, f12pair.sh
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv; M=/mnt/steamlibrary/g2048math
bash $A/f12ref.sh | tee $A/f12ref.txt
grep -q "held with the same key 994; mask equal to best_dirs 994; move played inside best_dirs by free12 (src 1, table 7) 994" $A/f12ref.txt || { echo "f12all: REFERENCE CHECK FAILED"; exit 4; }
bash $A/f12pair.sh $M/mstore/f12_r0_best.cs $A/f12_roots562x4.bin 61125

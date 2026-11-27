#!/bin/bash
export RAYON_NUM_THREADS=2
for K in $@; do for f in rowfrozen blockfrozen blockfloat rowfloat block2x2; do
  L=$(python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/frames_lay.py $K $f)
  echo "=== K $K $f"
  /usr/bin/time -f "%e s %M KB" /mnt/steamlibrary/g2048math/tgt_lean/release/minifree 4 6 $K --only $L 2>&1 | head -4
  /mnt/steamlibrary/g2048math/tgt_lean/release/minifree 4 6 $K --only $L 2>/dev/null | grep -E "  (XXXX/XXXX/..../....|XXXX/.XXX/..../....|XXXX/..XX/..../....|XXX./XXX./XX../....|XXX./XXX./X.../....|XXX./XXX./..../....)$" 
done; done

#!/bin/bash
# frames_run2.sh G K FAMILY...: one minifree run per family, header and the canonical layouts
export RAYON_NUM_THREADS=2
G=$1; K=$2; shift 2
for f in $@; do
  L=$(python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/frames_lay.py $K $f)
  echo "=== G $G K $K $f"
  /usr/bin/time -f "%e s %M KB" /mnt/steamlibrary/g2048math/tgt_lean/release/minifree 4 $G $K --only $L > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/fr_tmp_$G_$K_$f.txt 2>&1
  head -3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/fr_tmp_$G_$K_$f.txt; tail -1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/fr_tmp_$G_$K_$f.txt
  grep -E "  (XXXX/XXXX/..../....|XXXX/.XXX/..../....|XXXX/..XX/..../....|XXX./XXX./XX../....|XXX./XXX./X.../....|XXX./XXX./..../....|XX../XX../XX../XX..|XX../XX../XX../X...)$" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/fr_tmp_$G_$K_$f.txt | sort -u
done

#!/bin/bash
# runs/tbplay.sh WEIGHTS GAMES SEED PLY OUT [POOL]: games with every solved frame of tag f94 (the .pol.done of
# /mnt/steamlibrary/g2048math/tb, longer horizons first) and a PLY-ply search outside the frames, from an empty board
# or from POOL. The game lines go to OUT (luck format). Table rule from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
ulimit -n 262144 2>/dev/null || ulimit -n 65536 2>/dev/null   # tables keep three files per layer open (six tables: 72,000 files)
M=/mnt/steamlibrary/g2048math; W=$1; GAMES=$2; SEED=$3; PLY=$4; OUT=$5; POOL=$6
# order: the level 9 frame, the chained frames (tag f94ch), then the other frames of tag f94 (level 8 before level 7)
TB=""; for d in $M/tb/f94_*_g9_*.pol.done $M/tb/f94ch_*.pol.done $M/tb/f94_*_g8_*.pol.done $M/tb/f94_*_g7_*.pol.done; do [ -f "$d" ] || continue; p=${d%.done}; n=$(basename $p .pol); n=${n#f94ch_}; s=runs/tbspec/${n#f94_}.txt; [ -f "$s" ] || s=runs/tbspec/$n.txt; [ -f "$s" ] && TB="$TB --tb $s:$p"; done
echo "frames in play: $(echo $TB | tr ' ' '\n' | grep -c pol)"
# TBFIRST="--tb SPEC:POLICY ..." in the environment: frames asked before all the others (the row frames)
target/release/luck "$W" 8x6 $GAMES $SEED $PLY ${POOL:+--pool $POOL} --out "$OUT" $TBFIRST $TB $TBEXTRA | tail -2 | cut -c1-300
python3 runs/luckfit.py "$OUT" --line

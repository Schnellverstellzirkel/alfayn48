#!/bin/bash
# runs/tbempty.sh WEIGHTS GAMES SEED: the frames of the game before the first 16384, then the whole player from an
# empty board. 1) trace of 1024 3-ply games from an empty board (luck --trace). 2) specs of the chains of 6 tiles or
# more at level 7 whose largest tile is 8192 (runs/tbspec.py, prefix f94e_g7). 3) solve them (runs/tbsolve.sh, every
# exit valued). 4) GAMES games at 3-ply from an empty board with every solved frame (all the .pol.done of tb/), into
# eval/luck_f94_scratch3_tball.txt. Table rule from the environment.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; W=$1; GAMES=$2; SEED=$3
T=$M/pools/trace_f94_3ply_empty.bin
[ -s $T ] || target/release/luck "$W" 8x6 1024 99 3 --trace $T --out eval/luck_f94_empty_trace.txt | tail -1 | cut -c1-200
python3 runs/tbspec.py $T 7 20 runs/tbspec/f94e_g7 6 2000 | tail -40
E=""; for f in runs/tbspec/f94e_g7_13_*.txt; do [ -f "$f" ] && E="$E $f"; done
echo "frames before the first 16384:$E"
[ -n "$E" ] && G2048_LOADFROM= TBMODE=--eager /bin/bash runs/tbsolve.sh "$W" f94 $E
# the frames of the longer horizon first: the first frame that holds a board is the one played
TB=""; for d in $M/tb/f94_*_g8_*.pol.done $M/tb/f94_*_g7_*.pol.done; do [ -f "$d" ] || continue; p=${d%.done}; n=$(basename $p .pol); s=runs/tbspec/${n#f94_}.txt; [ -f "$s" ] && TB="$TB --tb $s:$p"; done
echo "frames in play: $(echo $TB | tr ' ' '\n' | grep -c pol)"
target/release/luck "$W" 8x6 $GAMES $SEED 3 --out eval/luck_f94_scratch3_tball.txt $TB | tail -2 | cut -c1-300
python3 runs/luckpair.py eval/luck_j11f94_scratch3.txt eval/luck_f94_scratch3_tball.txt | tail -1

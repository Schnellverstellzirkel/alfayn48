#!/bin/bash
# runs/xluck.sh X.out [X.tr] (data agent 2026-11-27): the exact luck side file X.xv of a traced run, for luckfit.py --pair --common .xv.
#   places 0, 2, ...: one arrival column per dictionary of XV_DICTS (result less the exact table value of the arrival board; use only
#     for arms that play the same conf from the arrival sum on);
#   next 10 places: the epoch luck (per-spawn luck from the block game on every board whose tiles of 64 and more are all different,
#     9, 8 and 7 blocks, by band of the tile sum; mean zero for any player, valid in every read).
# Measured on the 20,000 old-live games from empty: luck bands +- 0.226, bands + epoch luck +- 0.161, with the 32640 column +- 0.140.
# X.tr = the whole-game tracex trace of the run (a .zst trace is unpacked to the scratch folder first).
# Env: XV_DICTS (default the 31744 dictionary if it exists, and the 32640 one), XV_COUNTS (block layouts to solve for; default: counted
# on this trace), XV_ROLE (planner role, default data), XV_WORK (work folder). Every step is a short-lane job of the planner.
set -u
G=/home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
OUT=$1; TR=${2:-${OUT%.out}.tr}; ROLE=${XV_ROLE:-data}; W=${XV_WORK:-$(dirname $OUT)/xluck_work}; mkdir -p $W; cd $G
B=$G/target/release/repr_epochluck; Q="bash runs/qrun.sh $ROLE 2 2 --short --"
D=${XV_DICTS:-$(ls $M/xv/xv31744_u8x.npz 2>/dev/null) $M/xv/xv32640_sq8y.npz}
case $TR in *.zst) R=$W/$(basename ${TR%.zst}).raw; [ -s $R ] || $Q zstd -dc $TR -o $R || exit 1; TR=$R;; esac
C=${XV_COUNTS:-$W/$(basename $TR).count6}
[ -s $C ] || $Q $B count $C 6 $TR > $W/count.log 2>&1 || { tail -2 $W/count.log; exit 2; }
E=""
for k in 9 8 7; do $Q $B luck $W 6 $k $C 8e7 $TR > $W/luck$k.log 2>&1 || { tail -2 $W/luck$k.log; exit 3; }; E="$E,$W/$(basename $TR).el6k$k"; done
DA=""; for d in $D; do DA="$DA --dict $d"; done
python3 runs/xvcol.py col $OUT --tr $TR $DA --ep ${E#,}

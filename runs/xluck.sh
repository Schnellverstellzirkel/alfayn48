#!/bin/bash
# runs/xluck.sh X.out [X.tr] (data agent 2026-11-27, rewritten 2026-11-28): the exact luck side file X.xv of a traced run, for
#   luckfit.py A.out --pair B.out --common .xv     (line "common column .xv with the main columns")
# Columns of X.xv:
#   1. one arrival column per dictionary of XV_DICTS: result less the calibrated exact table value of the game's first board at 31744
#      (u8x's probe values, calibrated on the 53,427 base arrivals) and at 32640 (sq8y's exact values). Use them only for arms that
#      play the same conf from the arrival sum on. XV_DICTS=none leaves them out.
#   2. the epoch luck: per-spawn luck from the block game on every board whose tiles of 64 and more (9, 8, 7, 6 blocks) or of 128 and
#      more (8, 7 blocks) are all different, by band of the tile sum. Mean zero for any player, so valid in every read.
#   3. the closure luck: per-spawn luck of the last stage (31744 on) from the values of uni8q's closure (M/xv/u8D_closure.val, 84.1M
#      boards, src/bin/repr_closurev.rs and repr_xluck.rs). Also a per-spawn luck, valid in every read. XV_VAL=none leaves it out.
# Measured on the 20,000 old-live games from empty (error of the rate): luck bands 0.226; bands + epoch luck 0.136; + closure luck
# 0.118 (all valid in every read); bands + epoch luck + arrival columns 0.102. Unpaired halves of 8,000 games: difference +- 0.50 with the bands, +- 0.23 with X.xv.
# X.tr = the whole-game tracex trace of the run (a .zst trace is unpacked into the work folder first; without a trace X.demo is used).
# Env: XV_DICTS, XV_VAL, XV_ROLE (planner role, default data), XV_VALUE (default 58), XV_WORK (work folder, default xluck_work beside X.out).
# One planner job of 2 cores and 5 GB, about 2 minutes for 4,000 games. XV_JOB=1 marks the call inside that job.
set -u
G=/home/amipo/workspace/alfayn48; M=/mnt/steamlibrary/g2048math
OUT=$1; TR=${2:-${OUT%.out}.tr}; W=${XV_WORK:-$(dirname $OUT)/xluck_work}; mkdir -p $W; cd $G
if [ "${XV_JOB:-0}" != 1 ]; then exec bash runs/qrun.sh ${XV_ROLE:-data} 2 5 --est 300 --value ${XV_VALUE:-58} -- env XV_JOB=1 XV_WORK=$W XV_DICTS="${XV_DICTS:-}" XV_VAL="${XV_VAL:-}" XV_FIX="${XV_FIX:-0}" bash runs/xluck.sh $OUT $TR; fi
B=$G/target/release/repr_epochluck
D=${XV_DICTS:-$M/xv/xv31744_u8xcal.npz $M/xv/xv32640_sq8y.npz}; [ "$D" = none ] && D=""
# the trace: X.tr as it is; a .zst trace unpacked; or, when there is no trace, architecture's X.demo (G2048_DEMO=1, 2 bits a move) turned
# back into the tracex words by M/bin/demo2trace. XV_FIX=1 sends the words through M/bin/tracefix (traces of spawn rule 3, where the
# next board equals the afterstate plus one tile only up to a turn).
FIX=cat; [ "${XV_FIX:-0}" = 1 ] && FIX=$M/bin/tracefix
if [ ! -s "$TR" ] && [ -s ${OUT%.out}.demo ]; then R=$W/$(basename ${OUT%.out}).raw; [ -s $R ] || $M/bin/demo2trace ${OUT%.out}.demo | $FIX > $R || exit 1; TR=$R
else case $TR in *.zst) R=$W/$(basename ${TR%.zst}).raw; [ -s $R ] || zstd -dc $TR | $FIX > $R || exit 1; TR=$R;;
  *) if [ "$FIX" != cat ]; then R=$W/$(basename $TR).raw; [ -s $R ] || $FIX < $TR > $R || exit 1; TR=$R; fi;; esac; fi
N=$(basename $TR); E=""
for g in 6 7; do [ -s $W/$N.count$g ] || $B count $W/$N.count$g $g $TR > $W/count$g.log 2>&1 || { tail -2 $W/count$g.log; exit 2; }; done
for gk in 6:9:3.5e8 6:8:3.5e8 6:7:3.5e8 6:6:5e8 7:8:3.5e8 7:7:3.5e8; do g=${gk%%:*}; r=${gk#*:}; k=${r%%:*}; bud=${r#*:}
  $B luck $W $g $k $W/$N.count$g $bud $TR > $W/luck${g}_$k.log 2>&1 || { tail -2 $W/luck${g}_$k.log; exit 3; }; E="$E --ep $W/$N.el${g}k$k"; done
DA=""; for d in $D; do DA="$DA --dict $d"; done
VAL=${XV_VAL:-$M/xv/u8D_closure.val}; CL=""
if [ "$VAL" != none ] && [ -s "$VAL" ]; then $G/target/release/repr_xluck $M/blkz/uni8q/meta.txt $VAL $TR $W/$N.xl 31744 > $W/xl.log 2>&1 || { tail -2 $W/xl.log; exit 4; }; CL="--cols $W/$N.xl:3:3"; fi
python3 runs/xvcol.py col $OUT --tr $TR $DA $E $CL

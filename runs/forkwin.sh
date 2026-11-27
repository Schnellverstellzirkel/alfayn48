#!/bin/bash
# forkwin.sh CONF SEED LO HI OUT [GAMES [FIRST [LUCK ARGS...]]] (architecture agent 2, 2026-11-27): the merge-back fork, for an arm that
# acts only on boards with a tile sum in [LO, HI) (a carry window, a squeeze table, a rule gated by tile sum) and is the control
# (stack6, runs/player_stack6.conf) everywhere else. Plays the empty-start games of SEED with runs/player.sh and CONF:
#   under LO      every board is replayed from the control's trace (as runs/forkarm.sh);
#   from LO       the arm searches;
#   from HI on    at every band start (the first board of the game with a tile sum >= k * 1024) the arm's board is compared with the
#                 control's board at the same move number. When they are equal, the rest of the game is the control's game: it is
#                 replayed from the trace and the luck bands from that band on are copied from the control's line. A game that is
#                 still away from the control keeps searching to its end.
# The output equals the fork at LO (runs/forkarm.sh CONF SEED LO) byte for byte when CONF plays and values every board outside
# [LO, HI) as the control does. Proved on seed 1 chunk 0 for three window arms (SPEED.md 2026-11-27). luck's --follow TRACE:OUT:LO:HI
# (luck_v43e). The two arms of a pair see the same 2 or 4 at the same move number, so their tile sums are equal at the same move
# number, and about 9 games in 10 that left the control stand on its exact board again within two bands (SPEED.md, merge map).
# LO and HI: multiples of 1024. LO at most the lowest tile sum where the arm can change a move or a value; HI at least the highest
# tile sum where it can, plus one (an arm on the carry at c with its window: LO = (c - 256) rounded down, HI = c + 1024).
# luck does not check the window, so a new kind of arm gets one chunk compared with its fork at LO first:
#   bash runs/forkarm.sh CONF SEED LO A.out 250 0 with FORK_BIN=$M/bin/luck_v43e FORK_TRACES=out/fork/sSEED, against forkwin's 250.
# Several windows (luck_v43f): FORK_WINDOWS=L1:H1:L2:H2... replaces LO:HI (give the first L as LO and the last H as HI). The arm
# searches inside each window; between two windows a merged game is replayed up to the next window.
# Plain fork (luck_v43f): FORK_PLAIN=1. The windows are any tile sums (not only multiples of 1024), the arm's board is compared with
# the control's at every move outside the windows, and the luck columns of OUT are written as 0: read the game columns only (won,
# 16384, moves, score, last tile sum; python3 runs/luckfit.py is not for this file). The cheapest paired read of a window arm.
# Spawn rule: FORK_RULE=0 (default: the old rule, controls in out/fork) or FORK_RULE=3 (canonical play, controls in out/forks3; the
# helper sets G2048_SPAWN=3). An arm is only ever paired with a control of the same rule; the folder name carries the rule.
# An arm that acts from LO to the end of the game: HI = 32768 (it then never merges back, as runs/forkarm.sh, but against stack6).
# G2048_ARR=31744,32640 and G2048_DEMO=1 pass through (arrival boards in OUT's stem + .arr, the games in .demo).
# Control files: DIR/sSEED/t_cF.zst (whole-game --trace --tracex traces of the stack6 arm from empty, F = 0, 250, ..., 3750) and
# DIR/stack6_empty_4000_SEED.out (its lines), DIR = out/fork or out/forks3. FORK_TRACES, FORK_CONTROL and FORK_BIN override them. The traces of the games
# played stay in memory whole (about 0.24 MB a game: 1 GB for 4,000 games). Wrap in runs/qrun.sh as a card job:
#   runs/qrun.sh ROLE 1 7 --gpu 600 --gshared f94:5800 --shared f94:6 --value V -- env G2048_GPUCHUNK=65536 bash runs/forkwin.sh ...
conf=$1 seed=$2 lo=$3 hi=$4 out=$5 games=${6:-4000} first=${7:-0}; shift 5; shift $(( $# < 2 ? $# : 2 ))
G=/home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
rule=${FORK_RULE:-0}; D=$G/out/fork; [ "$rule" != 0 ] && D=$G/out/forks$rule
T=${FORK_TRACES:-$D/s$seed}; C=${FORK_CONTROL:-$D/stack6_empty_4000_$seed.out}; BIN=${FORK_BIN:-$M/bin/luck_v43f}
[ -n "$out" ] || { echo "forkwin: CONF SEED LO HI OUT [GAMES [FIRST [LUCK ARGS...]]]"; exit 2; }
[ -s "$C" ] || { echo "forkwin: no control $C"; exit 2; }
spec=${FORK_WINDOWS:-$lo:$hi}; pa=(); [ "${FORK_PLAIN:-0}" = 1 ] && pa=(--fplain)
[ "${spec%%:*}" = "$lo" ] || { echo "forkwin: FORK_WINDOWS must start at LO"; exit 2; }
if [ "${FORK_PLAIN:-0}" != 1 ]; then for v in ${spec//:/ }; do [ $((v % 1024)) = 0 ] && [ "$v" -le 32768 ] || { echo "forkwin: window bounds must be multiples of 1024, at most 32768 (any tile sum with FORK_PLAIN=1)"; exit 2; }; done; fi
[ "$lo" -lt "$hi" ] || { echo "forkwin: LO < HI"; exit 2; }
fs=$(seq 0 250 $(( (first + games - 1) / 250 * 250 )))
for f in $fs; do [ -s $T/t_c$f.zst ] || { echo "forkwin: no trace $T/t_c$f.zst"; exit 2; }; done
cd $G
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT|G2048_ALLOCWAIT|G2048_ARR|G2048_DEMO) ;; *) unset $v;; esac; done
[ "$rule" != 0 ] && export G2048_SPAWN=$rule
fifo=$T/.fifow.$$; rm -f $fifo; mkfifo $fifo
( for f in $fs; do cat $T/t_c$f.zst; done | zstd -dc > $fifo ) & zp=$!
fa=(); [ "$first" -gt 0 ] && fa=(--first $first)
PLAYER_CONF=$conf PLAYER_BIN=$BIN bash runs/player.sh $games $seed $out "" "${fa[@]}" --follow $fifo:$C:$spec "${pa[@]}" "$@"; rc=$?
pkill -P $zp 2>/dev/null; kill $zp 2>/dev/null; rm -f $fifo
grep -h 'merged back' ${out%.*}.log 2>/dev/null | cut -c1-200
exit $rc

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
# Control files: out/fork/sSEED/t_cF.zst (whole-game --trace --tracex traces of the stack6 arm from empty, F = 0, 250, ..., 3750) and
# out/fork/stack6_empty_4000_SEED.out (its lines). FORK_TRACES, FORK_CONTROL and FORK_BIN override them. The traces of the games
# played stay in memory whole (about 0.24 MB a game: 1 GB for 4,000 games). Wrap in runs/qrun.sh as a card job:
#   runs/qrun.sh ROLE 1 7 --gpu 600 --gshared f94:5800 --shared f94:6 --value V -- env G2048_GPUCHUNK=65536 bash runs/forkwin.sh ...
conf=$1 seed=$2 lo=$3 hi=$4 out=$5 games=${6:-4000} first=${7:-0}; shift 5; shift $(( $# < 2 ? $# : 2 ))
G=/home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
T=${FORK_TRACES:-$G/out/fork/s$seed}; C=${FORK_CONTROL:-$G/out/fork/stack6_empty_4000_$seed.out}; BIN=${FORK_BIN:-$M/bin/luck_v43e}
[ -n "$out" ] || { echo "forkwin: CONF SEED LO HI OUT [GAMES [FIRST [LUCK ARGS...]]]"; exit 2; }
[ -s "$C" ] || { echo "forkwin: no control $C"; exit 2; }
[ $((lo % 1024)) = 0 ] && [ $((hi % 1024)) = 0 ] && [ "$lo" -lt "$hi" ] && [ "$hi" -le 32768 ] || { echo "forkwin: LO and HI must be multiples of 1024, LO < HI <= 32768"; exit 2; }
fs=$(seq 0 250 $(( (first + games - 1) / 250 * 250 )))
for f in $fs; do [ -s $T/t_c$f.zst ] || { echo "forkwin: no trace $T/t_c$f.zst"; exit 2; }; done
cd $G
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT|G2048_ALLOCWAIT|G2048_SPAWN|G2048_ARR) ;; *) unset $v;; esac; done
fifo=$T/.fifow.$$; rm -f $fifo; mkfifo $fifo
( for f in $fs; do cat $T/t_c$f.zst; done | zstd -dc > $fifo ) & zp=$!
fa=(); [ "$first" -gt 0 ] && fa=(--first $first)
PLAYER_CONF=$conf PLAYER_BIN=$BIN bash runs/player.sh $games $seed $out "" "${fa[@]}" --follow $fifo:$C:$lo:$hi "$@"; rc=$?
pkill -P $zp 2>/dev/null; kill $zp 2>/dev/null; rm -f $fifo
grep -h 'merged back' ${out%.*}.log 2>/dev/null | cut -c1-200
exit $rc

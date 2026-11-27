#!/bin/bash
# forkarm.sh CONF SEED LO OUT [GAMES [FIRST [LUCK ARGS...]]] (architecture agent 2026-11-27): a forked arm. Plays the empty-start games of
# SEED with runs/player.sh and CONF, but every board with a tile sum under LO is replayed from the stack5 trace of that game (the spawns
# from the game's own generator, each board checked against the trace) and the luck bands under LO are copied from the cached stack5
# control c_5ba50e4da816_empty_4000_SEED.out; the search runs only from the first board at or above LO. luck's --follow TRACE:OUT:LO
# (scheduling agent 2026-11-23). The output equals a full from-empty run of CONF byte for byte when CONF plays and values every board under
# LO as stack5 does (proved on seed 1 at 31744 for stack5 and runs/player_stack6.conf; see SPEED.md 2026-11-27).
# LO: a multiple of 1024, at most the lowest tile sum at which the arm's change can change a move or a value (a table that answers from
# sum S: LO = S rounded down to 1024). GAMES default 4000, FIRST default 0 (absolute game numbers, as player.sh --first).
# Traces: out/fork/sSEED/t_cF.zst (F = 0, 250, ..., 3750; whole games, zstd), streamed through a FIFO, nothing written to disk.
# FORK_TRACES overrides the trace folder, FORK_BIN the binary (default luck_v43d, the arm build). Wrap in runs/qrun.sh as a card job.
conf=$1 seed=$2 lo=$3 out=$4 games=${5:-4000} first=${6:-0}; shift 4; shift $(( $# < 2 ? $# : 2 ))
G=/home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
T=${FORK_TRACES:-$G/out/fork/s$seed}; C=$M/traces/base/c_5ba50e4da816_empty_4000_$seed.out; BIN=${FORK_BIN:-$M/bin/luck_v43d}
[ -s "$C" ] || { echo "forkarm: no control $C"; exit 2; }
[ $((lo % 1024)) = 0 ] && [ "$lo" -le 32768 ] || { echo "forkarm: LO must be a multiple of 1024, at most 32768"; exit 2; }
fs=$(seq 0 250 $(( (first + games - 1) / 250 * 250 )))
for f in $fs; do [ -s $T/t_c$f.zst ] || { echo "forkarm: no trace $T/t_c$f.zst"; exit 2; }; done
cd $G
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT|G2048_ALLOCWAIT|G2048_ARR) ;; *) unset $v;; esac; done
fifo=$T/.fifo.$$; rm -f $fifo; mkfifo $fifo
( for f in $fs; do cat $T/t_c$f.zst; done | zstd -dc > $fifo ) & zp=$!
fa=(); [ "$first" -gt 0 ] && fa=(--first $first)
PLAYER_CONF=$conf PLAYER_BIN=$BIN bash runs/player.sh $games $seed $out "" "${fa[@]}" --follow $fifo:$C:$lo "$@"; rc=$?
pkill -P $zp 2>/dev/null; kill $zp 2>/dev/null; rm -f $fifo; exit $rc

#!/bin/bash
# runs/sched/follow.sh LO GAMES SEED POOL OUT [ARM ARGS...] (scheduling agent, 2026-11-23, STRATEGY round 2 idea 2)
# Paired read of an arm whose play differs from the base only on boards with a tile sum of LO or more (LO a multiple of 1024).
# The base (PLAYER_CONF, PLAYER_BIN, default bin/luck_fol2 since 2026-11-24 00:12, the same bytes as luck_fol) comes from the base catalog (runs/sched/bases.py, since 23:30):
# a base of the same key, pool and seed with GAMES games or more is reused, else it is played once and registered.
# The arm replays the base's moves under LO (--follow) and searches from LO on.
# Byte check 15:33: on 12 games from entry_28672, B full and B --follow under 31744 wrote the same bytes, in 6.5 s against 22.1 s.
# The arm must play as the base under LO: same conf, same luck options, a change gated by tile sum (--plysum LO:.., G2048_MAXLAMLO, ...).
# Read: python3 runs/luckfit.py BASE.out --pair OUT (the base path is printed; with a longer base, read its first GAMES lines).
# POOL "-" = from an empty board.
LO=$1; G=$2; S=$3; P=$4; OUT=$5; shift 5
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_BIN=${PLAYER_BIN:-/mnt/steamlibrary/g2048math/bin/luck_trim2}
read -r BO BT < <(python3 runs/sched/bases.py make "$P" $S $G) || true
[ -s "$BO" ] || { echo "follow: the base run failed"; exit 3; }
echo "follow: base $BO ($(wc -l < $BO) games)"
PA=(""); [ "$P" = - ] || PA=($P)
bash runs/player.sh $G $S $OUT "${PA[@]}" "$@" --follow $BT:$BO:$LO

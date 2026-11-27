#!/bin/bash
# runs/pairtest.sh ARM_CONF GAMES SEED [POOL] [options] (scheduling agent, 2026-11-25): a paired test of one arm against the
# live conf that plays only the arm. The control arm is the live conf's cached base for POOL and SEED (runs/sched/bases.py,
# the catalog in /mnt/steamlibrary/g2048math/traces/catalog.jsonl), so a paired test costs one arm instead of two.
#
#   ARM_CONF   the arm's conf: a copy of runs/player.conf with the change (any BIN, tables, env lines)
#   GAMES      games in all (game g of both arms starts from the same board and spawns: seed and luck --first)
#   SEED       the seed of a cached base; list them with: python3 runs/sched/bases.py list
#   POOL       a pool file, or "-" (the default) for an empty board
# Options:
#   --looks K      group-sequential looks (default 4), at chunk ends near GAMES*k/K; a luck-adjusted gain that crosses the
#                  one-sided O'Brien-Fleming bound stops the test early (a clear gain). Flat and negative reads run in full.
#   --chunk N      games a chunk (default 250); a stopped job resumes at its first missing chunk
#   --env K=V      env for the arm only (repeatable), for example --env G2048_MSTORE=u8m_CD.cs:1
#   --name NAME    the result directory /mnt/steamlibrary/g2048math/pairtest/NAME (default: the arm conf's base name and seed)
#   --make-control play the control base first when none is cached (both arms then cost; the base stays in the catalog)
#   --ram GB, --gpu MIB, --value V, --kind ROLE   the planner declaration when it submits itself (defaults 6, 600, 60, speed)
# Called outside a planner job, it submits itself through runs/qrun.sh as a card client of the shared f94 weights and waits.
# Result: one line a look, then "pairtest NAME: ..." with the read; files: t_cK.out (chunks), treat.out, looks.txt, result.txt.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 9
[ $# -ge 3 ] || { sed -n '2,21p' "$0"; exit 2; }
export G2048_ALLOCWAIT=${G2048_ALLOCWAIT:-900}   # 2026-11-27 (coordinator): a card alloc waits up to 15 min for room (src/cuda.rs alloc), not 120 s; stack5 chunks reach 1 GiB peaks
ARM=$1; GAMES=$2; SEED=$3; shift 3
POOL=-; [ $# -gt 0 ] && [ "${1#--}" = "$1" ] && { POOL=$1; shift; }
LOOKS=4; CH=250; NAME=; MAKEC=0; RAM=6; GPU=600; VALUE=60; KIND=speed; AENV=()
while [ $# -gt 0 ]; do case $1 in
  --looks) LOOKS=$2; shift 2;; --chunk) CH=$2; shift 2;; --env) AENV+=("$2"); shift 2;; --name) NAME=$2; shift 2;;
  --make-control) MAKEC=1; shift;; --ram) RAM=$2; shift 2;; --gpu) GPU=$2; shift 2;; --value) VALUE=$2; shift 2;; --kind) KIND=$2; shift 2;;
  *) echo "pairtest: unknown option $1"; exit 2;; esac; done
[ -f "$ARM" ] || { echo "pairtest: no arm conf $ARM"; exit 2; }
[ "$POOL" = - ] || [ -f "$POOL" ] || { echo "pairtest: no pool $POOL"; exit 2; }
NAME=${NAME:-$(basename "$ARM" .conf)_${SEED}_${GAMES}}
if [ -z "$G2048_QJOB" ]; then   # not inside a planner job: submit itself as a card client and wait for it
  exec runs/qrun.sh "$KIND" 1 "$RAM" --gpu "$GPU" --gshared f94:5800 --shared f94:6 --value "$VALUE" -- bash runs/pairtest.sh "$ARM" "$GAMES" "$SEED" "$POOL" \
    --looks "$LOOKS" --chunk "$CH" --name "$NAME" $( [ $MAKEC = 1 ] && echo --make-control ) $(for e in "${AENV[@]}"; do printf -- '--env %s ' "$e"; done)
fi
D=/mnt/steamlibrary/g2048math/pairtest/$NAME; mkdir -p "$D"; t0=$(date +%s)
# the control: the live conf in a clean env (the caller's G2048_* and PLAYER_* must not move the key)
CENV=(env -u PLAYER_CONF -u PLAYER_BIN -u PLAYER_DROP -u PLAYER_NET -u PLAYER_PLY $(env | grep -oE '^G2048_[A-Z0-9_]+' | grep -vE '^G2048_(QJOB|GPUW|GPUCHUNK|GPUWAIT)$' | sed 's/^/-u /'))
CK=$("${CENV[@]}" python3 runs/sched/bases.py key | cut -d' ' -f1)
CB=$("${CENV[@]}" python3 runs/sched/bases.py find "$POOL" "$SEED" "$GAMES" --out-only | cut -d' ' -f1)
if [ -z "$CB" ]; then
  [ $MAKEC = 1 ] || { echo "pairtest: no cached control for key $CK, pool $POOL, seed $SEED, $GAMES games. Use a cached seed (python3 runs/sched/bases.py list) or add --make-control"; exit 4; }
  echo "pairtest: no cached control: playing it into the catalog first ($(date +%H:%M))"
  CB=$("${CENV[@]}" python3 runs/sched/bases.py make "$POOL" "$SEED" "$GAMES" --chunk "$CH" | tail -1 | cut -d' ' -f1) || { echo "pairtest: the control base failed"; exit 3; }
fi
AK=$(env PLAYER_CONF="$ARM" "${AENV[@]}" python3 runs/sched/bases.py key | cut -d' ' -f1)
{ echo "pairtest $NAME: arm $ARM (key $AK) against the live conf (key $CK), control $CB"; echo "games $GAMES seed $SEED pool $POOL looks $LOOKS chunk $CH env ${AENV[*]:-none} started $(date '+%F %T')"; } | tee "$D/result.txt"
[ "$AK" = "$CK" ] && echo "pairtest: note: the arm has the live key, so it should read 0 exactly (an identity check)"
PA=""; [ "$POOL" = - ] || PA=$POOL
nk=$(( (GAMES + CH - 1) / CH )); : > "$D/looks.txt"; k=1; stop=0; play=0
for c in $(seq 0 $((nk - 1))); do
  f=$((c * CH)); n=$(( GAMES - f < CH ? GAMES - f : CH )); o=$D/t_c$f.out
  if [ -f "$o" ] && [ "$(wc -l < "$o")" = "$n" ]; then :; else
    t1=$(date +%s)
    env -u PLAYER_DROP -u PLAYER_BIN PLAYER_CONF="$ARM" "${AENV[@]}" bash runs/player.sh "$n" "$SEED" "$D/t_c$f.part.out" "$PA" --first "$f" > "$D/t_c$f.log" 2>&1 \
      || { echo "pairtest: chunk $f failed ($(tail -1 "$D/t_c$f.log"))"; exit 3; }
    [ "$(wc -l < "$D/t_c$f.part.out")" = "$n" ] || { echo "pairtest: chunk $f has $(wc -l < "$D/t_c$f.part.out") of $n games"; exit 3; }
    mv "$D/t_c$f.part.out" "$o"; play=$((play + $(date +%s) - t1))
  fi
  done_n=$((f + n)); cat $(for g in $(seq 0 "$c"); do echo "$D/t_c$((g * CH)).out"; done) > "$D/treat.out"
  # a look at the first chunk end at or past GAMES*k/LOOKS
  if [ $((done_n * LOOKS)) -ge $((GAMES * k)) ] || [ $done_n = "$GAMES" ]; then
    python3 runs/pairtest.py look "$CB" "$D/treat.out" "$GAMES" "$LOOKS" "$k" | tee -a "$D/looks.txt"; r=${PIPESTATUS[0]}
    [ "$r" = 10 ] && { stop=1; break; }
    while [ $((done_n * LOOKS)) -ge $((GAMES * k)) ] && [ $k -le "$LOOKS" ]; do k=$((k + 1)); done
  fi
done
last=$(tail -1 "$D/looks.txt")
echo "pairtest $NAME: $(echo "$last" | cut -d'|' -f1-4 | sed 's/^look [0-9]* of [0-9]*: //') | $( [ $stop = 1 ] && echo "stopped early: clear gain" || echo "full run") | arm played $play s, $(( $(date +%s) - t0 )) s in all | control from the cache: $CB" | tee -a "$D/result.txt"

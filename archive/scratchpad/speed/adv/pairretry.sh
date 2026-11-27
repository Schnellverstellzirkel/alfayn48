#!/bin/bash
# architecture agent 2026-11-26 09:10: pairretry.sh NAME ARGS...: runs/pairtest.sh ARGS until "pairtest NAME: N of" is printed.
# A chunk lost to a full card (CUDA error 2 in alloc: a process outside the planner can take the card) resumes at the first missing chunk.
# 2026-11-27 03:35 (coordinator 03:22/03:27): a try lost to the card (its failure line holds "CUDA error 2") does not count toward the 6 tries
# that other failures get; card failures get up to 60 tries (60 s apart). G2048_ALLOCWAIT defaults to 900 s here, so the clients of the jobs this
# submits wait out another client's peak on the card (buffers grow to a request's size and stay for the chunk) in place of failing after 120 s.
NAME=$1; shift; cd /home/amipo/workspace/Glass-of-water/g2048
unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI G2048_DVLOG
export G2048_ALLOCWAIT=${G2048_ALLOCWAIT:-900}
other=0; card=0
while true; do
  out=$(bash runs/pairtest.sh "$@" 2>&1 | tee /dev/stderr)
  echo "$out" | grep -q "^pairtest $NAME: [0-9]* of" && exit 0
  why=$(echo "$out" | grep -E 'failed|rror' | tail -1 | cut -c1-160)
  echo "$out" | grep -q "chunk [0-9]* failed" || { echo "pairretry: $NAME ended without a read and without a chunk failure ($(date +%H:%M)): $why"; exit 3; }
  if echo "$why" | grep -q "CUDA error 2"; then card=$((card + 1)); else other=$((other + 1)); fi
  echo "pairretry: $NAME try ended without a read ($(date +%H:%M), card failures $card of 60, other failures $other of 6): $why"
  [ $card -ge 60 ] || [ $other -ge 6 ] && exit 3
  sleep 60
done

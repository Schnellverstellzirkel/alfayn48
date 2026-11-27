#!/bin/bash
# runahead.sh SEED (architecture agent 2026-11-27 07:45): while a chunk of stack5_empty_SEED waits for its CPU rescue, play the later
# missing chunks on the card with pairtest.sh's own chunk command (the same player.sh line, conf and arguments, so the same bytes),
# each into t_cF.part.out and then mv to t_cF.out, the way pairtest does. A chunk with a rescue listed is skipped; a chunk that fails
# (a chunk too big for the card: rescuewatch queues its rescue) is left and the next one is played. When this ends, stk5sup2 starts the
# seed's pairtest again, which finds the chunks and reads. Runs inside one qrun card job (value of the seed).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
SEED=$1; D=$M/pairtest/stack5_empty_$SEED; ARM=runs/player_stack5.conf
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=900
for c in $(seq 0 15); do f=$((c * 250)); o=$D/t_c$f.out
  [ -f "$o" ] && [ "$(wc -l < "$o")" = 250 ] && continue
  [ -f $A/rescue/s${SEED}_c$f.txt ] && { echo "runahead: seed $SEED chunk $f has a CPU rescue, skipped ($(date +%H:%M))"; continue; }
  for try in 1 2 3; do
    t1=$(date +%s)
    env -u PLAYER_DROP -u PLAYER_BIN PLAYER_CONF="$ARM" bash runs/player.sh 250 "$SEED" "$D/t_c$f.part.out" "" --first "$f" > "$D/t_c$f.log" 2>&1 &
    pp=$!; while kill -0 $pp 2>/dev/null; do   # a chunk that rescuewatch finds too big for the card is stopped at once and left to its rescue
      [ -f $A/rescue/s${SEED}_c$f.txt ] && { pkill -TERM -P $pp; echo "runahead: seed $SEED chunk $f is too big for the card; stopped, left to its CPU rescue ($(date +%H:%M))"; break; }; sleep 15; done
    wait $pp; rc=$?
    if [ $rc = 0 ] && [ "$(wc -l < "$D/t_c$f.part.out")" = 250 ]; then
      [ -f "$o" ] || mv "$D/t_c$f.part.out" "$o"; echo "runahead: seed $SEED chunk $f done on the card in $(( $(date +%s) - t1 )) s ($(date +%H:%M))"; break; fi
    echo "runahead: seed $SEED chunk $f try $try failed ($(tail -1 "$D/t_c$f.log" | cut -c1-120)) ($(date +%H:%M))"
    [ -f $A/rescue/s${SEED}_c$f.txt ] && break; sleep 60
  done
done
echo "runahead: seed $SEED pass ended ($(date +%H:%M))"

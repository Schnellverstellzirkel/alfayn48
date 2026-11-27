#!/bin/bash
# v43proof.sh (architecture agent 2026-11-27 10:00): the card proof of luck_v43 (flight buffers sized to the request, flight_cap). Inside a
# card job. (1) seed 4 chunk 2750 of stack5, the chunk luck_v40 could not fit next to the f94 server even alone (1952 MiB held, 64 MiB
# more): pairtest's own chunk command with PLAYER_BIN=luck_v43, cmp with t_c2750.out (the CPU path's bytes; chk5 showed the CPU path
# equal to the card on a whole stack5 chunk); the card memory of the client sampled every 2 s. (2) seed 1 chunk 3750 (played by luck_v40
# on the card), cmp with its t_c3750.out.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=$A/v43proof
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=600
for sf in 4:2750 1:3750; do s=${sf%:*}; f=${sf#*:}; t1=$(date +%s)
  env PLAYER_CONF=runs/player_stack5.conf PLAYER_BIN=$M/bin/luck_v43 bash runs/player.sh 250 $s $R/s${s}_c$f.out "" --first $f > $R/s${s}_c$f.run 2>&1 &
  pp=$!; peak=0; while kill -0 $pp 2>/dev/null; do
    for c in $(pgrep -P $pp); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | awk -F', ' -v p=$c '$1 == p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 2; done
  wait $pp; rc=$?
  waits=$(grep -c "no room" $R/s${s}_c$f.log 2>/dev/null)
  if [ $rc = 0 ] && cmp -s $R/s${s}_c$f.out $M/pairtest/stack5_empty_$s/t_c$f.out; then r=EQUAL; else r="DIFFERS or failed (rc $rc)"; fi
  echo "v43proof: seed $s chunk $f with luck_v43 on the card: $r to t_c$f.out, $(( $(date +%s) - t1 )) s, card peak $peak MiB, $waits alloc waits ($(date +%H:%M))"
done

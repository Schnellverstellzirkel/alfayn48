#!/bin/bash
# v43bproof.sh (architecture agent 2026-11-27 10:35, coordinator): luck_v43b on the card with G2048_FLIGHTLOG=1, the same chunk with the old
# sizing (G2048_CAPPOW2=1) and the new one (0): seed 5 chunk 2500 (luck_v40 held 1,950 MiB on it alone at 08:21) and seed 4 chunk 2750.
# Each run: cmp with t_cF.out, the client's card peak (2 s samples), alloc waits, and the largest flight list with its buffers (flightlog).
# G2048_ALLOCWAIT=120, so an old-sizing run that cannot fit fails in 2 min; its flightlog lines still show the request.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=$A/v43bproof
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=120 G2048_FLIGHTLOG=1
for sf in 5:2500 4:2750; do s=${sf%:*}; f=${sf#*:}; for p2 in 1 0; do t1=$(date +%s); o=$R/s${s}_c${f}_p$p2
  env G2048_CAPPOW2=$p2 PLAYER_CONF=runs/player_stack5.conf PLAYER_BIN=$M/bin/luck_v43b bash runs/player.sh 250 $s $o.out "" --first $f > $o.run 2>&1 &
  pp=$!; peak=0; while kill -0 $pp 2>/dev/null; do
    for c in $(pgrep -P $pp); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | awk -F', ' -v p=$c '$1 == p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 2; done
  wait $pp; rc=$?
  if [ $rc = 0 ] && cmp -s $o.out $M/pairtest/stack5_empty_$s/t_c$f.out; then r=EQUAL; else r="not equal or failed (rc $rc)"; fi
  echo "v43bproof: seed $s chunk $f CAPPOW2=$p2: $r, $(( $(date +%s) - t1 )) s, card peak $peak MiB, $(grep -c 'no room' $o.log 2>/dev/null) alloc waits; $(grep flightlog $o.log | tail -1) ($(date +%H:%M))"
done; done

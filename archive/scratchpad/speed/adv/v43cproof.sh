#!/bin/bash
# v43cproof.sh (architecture agent 2026-11-27 11:25, prepared; queued only on the coordinator's word): luck_v43c on the card with G2048_FLIGHTLOG=1,
# the same chunk with the exact hash sizing (G2048_HASHEXACT=1) and the bound of v43b (0): seed 5 chunk 2500 and seed 4 chunk 2750 (874 MiB under
# v43b CAPPOW2=1 at 10:53, the flight cap equal in both arms). Each run: cmp with t_cF.out, the card peak (2 s samples), alloc waits, the largest
# flight list, and the largest hash table the v43b bound asks against the one used (hashlog). G2048_ALLOCWAIT=120.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=$A/v43cproof; mkdir -p $R
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=120 G2048_FLIGHTLOG=1
for sf in 5:2500 4:2750; do s=${sf%:*}; f=${sf#*:}; for p2 in 0 1; do t1=$(date +%s); o=$R/s${s}_c${f}_p$p2
  env G2048_HASHEXACT=$p2 PLAYER_CONF=runs/player_stack5.conf PLAYER_BIN=$M/bin/luck_v43c bash runs/player.sh 250 $s $o.out "" --first $f > $o.run 2>&1 &
  pp=$!; peak=0; while kill -0 $pp 2>/dev/null; do
    for c in $(pgrep -P $pp); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | awk -F', ' -v p=$c '$1 == p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 2; done
  wait $pp; rc=$?
  if [ $rc = 0 ] && cmp -s $o.out $M/pairtest/stack5_empty_$s/t_c$f.out; then r=EQUAL; else r="not equal or failed (rc $rc)"; fi
  echo "v43cproof: seed $s chunk $f HASHEXACT=$p2: $r, $(( $(date +%s) - t1 )) s, card peak $peak MiB, $(grep -c 'no room' $o.log 2>/dev/null) alloc waits; $(grep flightlog $o.log | tail -1); $(grep hashlog $o.log | tail -1); buffers: $(grep -o "buflog: .*" $o.log | sort | uniq | tr "\n" ";" | cut -c1-400) ($(date +%H:%M))"
done; done

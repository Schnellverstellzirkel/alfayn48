#!/bin/bash
# v43bseed.sh (architecture agent 2026-11-27 12:15, coordinator's order): the whole-seed proof of luck_v43b. runs/player_stack5.conf with
# PLAYER_BIN=luck_v43b on empty seed 1, all 4,000 games, as pairtest plays them (16 chunks of 250 with --first F, the same player.sh line),
# each chunk compared with its slice of the control $M/traces/base/c_5ba50e4da816_empty_4000_1.out (the base is the 16 luck_v40 chunks in
# order), then the 16 outputs in order against the whole base. G2048_FLIGHTLOG=1 (no byte change): the largest flight list per chunk.
# Card peak of the client every 2 s. G2048_ALLOCWAIT=900; a chunk that fails is tried once more and then left out and reported.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=$A/v43bseed; mkdir -p $R
B=$M/traces/base/c_5ba50e4da816_empty_4000_1.out
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=900 G2048_FLIGHTLOG=1
T0=$(date +%s); neq=0; nbad=0
for f in $(seq 0 250 3750); do
  for try in 1 2; do t1=$(date +%s); o=$R/t_c$f; rm -f $o.out
    env PLAYER_CONF=runs/player_stack5.conf PLAYER_BIN=$M/bin/luck_v43b bash runs/player.sh 250 1 $o.out "" --first $f > $o.run 2>&1 &
    pp=$!; peak=0; while kill -0 $pp 2>/dev/null; do
      for c in $(pgrep -P $pp); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | awk -F', ' -v p=$c '$1 == p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 2; done
    wait $pp; rc=$?; n=$(wc -l < $o.out 2>/dev/null || echo 0)
    [ $rc = 0 ] && [ "$n" = 250 ] && break
    echo "v43bseed: chunk $f try $try failed (rc $rc, $n games, $(grep -o 'no room on the card for [0-9]* bytes' $o.log 2>/dev/null | tail -1)) ($(date +%H:%M))"
  done
  if [ "$n" = 250 ] && sed -n "$((f + 1)),$((f + 250))p" $B | cmp -s - $o.out; then r=EQUAL; neq=$((neq + 1)); elif [ "$n" != 250 ]; then r="FAILED ($n games)"; nbad=$((nbad + 1)); else r="NOT EQUAL"; nbad=$((nbad + 1)); fi
  fl=$(grep flightlog $o.log 2>/dev/null | tail -1 | sed 's/flightlog: largest list //')
  echo "v43bseed: chunk $f: $r, $(( $(date +%s) - t1 )) s, card peak $peak MiB, $(grep -c 'no room' $o.log 2>/dev/null) alloc waits; largest flight list $fl ($(date +%H:%M))"
done
cat $(for f in $(seq 0 250 3750); do echo $R/t_c$f.out; done) 2>/dev/null | cmp -s - $B && w="the 4,000 games in order are byte-EQUAL to the base" || w="the 4,000 games in order are NOT equal to the base"
echo "v43bseed: done: $neq of 16 chunks equal, $nbad not; $w; $(( ($(date +%s) - T0) / 60 )) min ($(date +%H:%M))"

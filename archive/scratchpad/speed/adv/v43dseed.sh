#!/bin/bash
# v43dseed.sh (architecture agent 2026-11-27 13:30, coordinator 13:2x): the whole-seed proof of luck_v43d (FLIGHTMAX 2^21 and HASHEXACT 1, the defaults),
# as v43bseed.sh: runs/player_stack5.conf with PLAYER_BIN=luck_v43d on empty seed 1, 16 chunks of 250 with --first F, each compared with its slice
# of $M/traces/base/c_5ba50e4da816_empty_4000_1.out, then all 4,000 in order. FLIGHTLOG on: per chunk the largest flight weight and list, flights
# split, the largest buffers. Card peak every 2 s. G2048_ALLOCWAIT=900; a chunk that fails is tried once more and then reported (no fallback:
# a v43d chunk without room would refute the cap). Resumable: queue it again with >> v43dseed.txt.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=$A/v43dseed; mkdir -p $R
B=$M/traces/base/c_5ba50e4da816_empty_4000_1.out
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=900 G2048_FLIGHTLOG=1
T0=$(date +%s); neq=0; nbad=0
for f in $(seq 0 250 3750); do
  # resumable (13:57): a chunk whose output already holds 250 games equal to its slice is kept, so a stopped proof goes on from the first missing chunk
  if [ "$(wc -l < $R/t_c$f.out 2>/dev/null)" = 250 ] && sed -n "$((f + 1)),$((f + 250))p" $B | cmp -s - $R/t_c$f.out; then neq=$((neq + 1)); echo "v43dseed: chunk $f: EQUAL (kept from an earlier run) ($(date +%H:%M))"; continue; fi
  for try in 1 2; do t1=$(date +%s); o=$R/t_c$f; rm -f $o.out
    env PLAYER_CONF=runs/player_stack5.conf PLAYER_BIN=$M/bin/luck_v43d bash runs/player.sh 250 1 $o.out "" --first $f > $o.run 2>&1 &
    pp=$!; peak=0; while kill -0 $pp 2>/dev/null; do
      for c in $(pgrep -P $pp); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | awk -F', ' -v p=$c '$1 == p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 2; done
    wait $pp; rc=$?; n=$(wc -l < $o.out 2>/dev/null || echo 0)
    [ $rc = 0 ] && [ "$n" = 250 ] && break
    echo "v43dseed: chunk $f try $try failed (rc $rc, $n games, $(grep -o 'no room on the card for [0-9]* bytes' $o.log 2>/dev/null | tail -1)) ($(date +%H:%M))"
  done
  if [ "$n" = 250 ] && sed -n "$((f + 1)),$((f + 250))p" $B | cmp -s - $o.out; then r=EQUAL; neq=$((neq + 1)); elif [ "$n" != 250 ]; then r="FAILED ($n games)"; nbad=$((nbad + 1)); else r="NOT EQUAL"; nbad=$((nbad + 1)); fi
  fl=$(grep "flightlog: largest list" $o.log 2>/dev/null | tail -1 | sed 's/flightlog: largest list //'); fw=$(grep "flightlog: largest flight weight" $o.log 2>/dev/null | tail -1 | sed 's/flightlog: largest flight weight //')
  sp=$(grep "flights split" $o.log 2>/dev/null | tail -1 | grep -o "^flightlog: [0-9]*" | grep -o "[0-9]*$"); bufs=$(grep -o "buflog: .*" $o.log 2>/dev/null | awk '{sub(/^buflog: /, ""); i = index($0, " grows to "); last[substr($0, 1, i - 1)] = substr($0, i + 10)} END {for (k in last) printf "%s %s; ", k, last[k]}')
  echo "v43dseed: chunk $f: $r, $(( $(date +%s) - t1 )) s, card peak $peak MiB, $(grep -c 'no room' $o.log 2>/dev/null) alloc waits; largest flight weight $fw, list $fl; flights split ${sp:-0} (at least); buffers: $bufs ($(date +%H:%M))"
done
cat $(for f in $(seq 0 250 3750); do echo $R/t_c$f.out; done) 2>/dev/null | cmp -s - $B && w="the 4,000 games in order are byte-EQUAL to the base" || w="the 4,000 games in order are NOT equal to the base"
echo "v43dseed: done: $neq of 16 chunks equal, $nbad not; $w; $(( ($(date +%s) - T0) / 60 )) min ($(date +%H:%M))"

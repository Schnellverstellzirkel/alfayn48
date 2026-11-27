#!/bin/bash
# v43dproof.sh (architecture agent 2026-11-27 13:40, coordinator 13:09 point 2): luck_v43d on seed 1 chunk 3000 of stack5, FLIGHTLOG on. 1. the defaults
# (FLIGHTMAX 2^21, HASHEXACT 1); 2. FLIGHTMAX=65536 (most flights split: the split path under load); 3. a stress run with the v43c sizing and no limit
# (GPUGATHER 5 ms, FLIGHTMAX 0, HASHEXACT 0, ALLOCWAIT 120), to make large flights; 4. the same stress with the defaults. Each: cmp with the control's
# slice, card peak, alloc waits, the largest flight weight and list, flights split, the largest buffers.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
B=$M/traces/base/c_5ba50e4da816_empty_4000_1.out; R=$A/v43dproof; mkdir -p $R
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_FLIGHTLOG=1
# run TAG OUT F BIN ALLOCWAIT [ENV...]: one chunk of 250 on the card, the client's card peak every 2 s
run() { local tag=$1 o=$2 f=$3 bin=$4 aw=$5; shift 5; local t1=$(date +%s); rm -f $o.out
  env "$@" G2048_ALLOCWAIT=$aw PLAYER_CONF=runs/player_stack5.conf PLAYER_BIN=$bin bash runs/player.sh 250 1 $o.out "" --first $f > $o.run 2>&1 &
  local pp=$! peak=0 c m; while kill -0 $pp 2>/dev/null; do
    for c in $(pgrep -P $pp); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | awk -F', ' -v p=$c '$1 == p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 2; done
  wait $pp; local rc=$? n=$(wc -l < $o.out 2>/dev/null || echo 0) r
  if [ "$n" = 250 ] && sed -n "$((f + 1)),$((f + 250))p" $B | cmp -s - $o.out; then r=EQUAL; elif [ "$n" != 250 ]; then r="FAILED (rc $rc, $n games)"; else r="NOT EQUAL"; fi
  local bufs=$(grep -o "buflog: .*" $o.log 2>/dev/null | awk '{sub(/^buflog: /, ""); i = index($0, " grows to "); last[substr($0, 1, i - 1)] = substr($0, i + 10)} END {for (k in last) printf "%s %s; ", k, last[k]}')
  echo "$tag chunk $f: $r, $(( $(date +%s) - t1 )) s, card peak $peak MiB, $(grep -c 'no room' $o.log 2>/dev/null) alloc waits $(grep -o 'no room on the card for [0-9]* bytes' $o.log | tail -1); $(grep "flightlog: largest flight weight" $o.log | tail -1 | sed "s/flightlog: //"); $(grep "flightlog: largest list" $o.log | tail -1 | sed "s/flightlog: //"); $(grep "flights split" $o.log | tail -1 | sed "s/flightlog: //" | cut -c1-60); $(grep hashlog $o.log | tail -1 | sed 's/hashlog: //'); largest buffers: $bufs ($(date +%H:%M))"
  [ "$r" = EQUAL ]; }
D=$M/bin/luck_v43d
run "v43dproof: defaults (FLIGHTMAX 2^21, HASHEXACT 1)" $R/c3000_def 3000 $D 180
run "v43dproof: FLIGHTMAX=65536" $R/c3000_f64k 3000 $D 180 G2048_FLIGHTMAX=65536
run "v43dproof: stress, v43c sizing (GATHER 5, FLIGHTMAX 0, HASHEXACT 0)" $R/c3000_s0 3000 $D 120 G2048_GPUGATHER=5 G2048_FLIGHTMAX=0 G2048_HASHEXACT=0
run "v43dproof: stress, defaults (GATHER 5)" $R/c3000_s1 3000 $D 180 G2048_GPUGATHER=5
echo "v43dproof: done ($(date +%H:%M))"

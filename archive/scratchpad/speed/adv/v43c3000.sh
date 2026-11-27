#!/bin/bash
# v43c3000.sh (architecture agent 2026-11-27 13:15, coordinator 13:09): seed 1 chunk 3000 of stack5 is a cliff case (luck_v43b alone on the card:
# client 1986 MiB, flight buffers 40 MiB, then no room for 8 MiB). 1. luck_v43c with the v43b hash bound (G2048_HASHEXACT=0, ALLOCWAIT 120): buflog
# names every buffer as it grows, so the cliff reads by buffer. 2. luck_v43c with the exact hash sizing (HASHEXACT=1, ALLOCWAIT 180): cmp with the
# control's slice, card peak, buflog. 3. The rest of the luck_v43b seed-1 proof, chunks 3250 to 3750 (ALLOCWAIT 180); a chunk without room is
# queued on the CPU path (v43bcpu.sh). FLIGHTLOG on throughout (no byte change).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
B=$M/traces/base/c_5ba50e4da816_empty_4000_1.out; R=$A/v43c3000; mkdir -p $R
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
  echo "$tag chunk $f: $r, $(( $(date +%s) - t1 )) s, card peak $peak MiB, $(grep -c 'no room' $o.log 2>/dev/null) alloc waits $(grep -o 'no room on the card for [0-9]* bytes' $o.log | tail -1); $(grep flightlog $o.log | tail -1 | sed 's/flightlog: //'); $(grep hashlog $o.log | tail -1 | sed 's/hashlog: //'); largest buffers: $bufs ($(date +%H:%M))"
  [ "$r" = EQUAL ]; }
run "v43c3000: HASHEXACT=0 (v43b bound)" $R/c3000_h0 3000 $M/bin/luck_v43c 120 G2048_HASHEXACT=0
run "v43c3000: HASHEXACT=1 (exact)" $R/c3000_h1 3000 $M/bin/luck_v43c 180 G2048_HASHEXACT=1
for f in 3250 3500 3750; do
  run "v43bseed: luck_v43b" $A/v43bseed/t_c$f $f $M/bin/luck_v43b 180 && continue
  grep -q "no room" $A/v43bseed/t_c$f.log && { echo "v43bseed: chunk $f queued on the CPU path ($(date +%H:%M))"; setsid nohup runs/qrun.sh speed 2 6 --timed --gpu 0 --shared f94:6 --value 55 --est 4500 -- bash $A/v43bcpu.sh $f >> $A/v43bcpu.txt 2>&1 < /dev/null & }
done
echo "v43c3000: done ($(date +%H:%M))"

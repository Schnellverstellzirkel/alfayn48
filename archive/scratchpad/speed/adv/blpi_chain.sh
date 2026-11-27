#!/bin/bash
# architecture agent 2026-11-26 06:35: data's late free11 window (opt3/f11pi), coordinator's card order of 06:30 (stack tests, then tech A's
# s3veto arms, then these batches: value 64). Batch 0 now. Then for i = 1 to 3: wait for data's pass A i (opt3/f11pi_A$i.txt prints
# "N boards without a live move"). If N >= 3M, run blist i on the new pool i. After each batch, check that every pool file has its blist
# file and touch f11pi/blist$i.done (data's waiter f11pi_wait.sh reads that marker). G2048_BLIST=3:live keeps every table active.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; D=$S/opt3/f11pi
cd /home/amipo/workspace/Glass-of-water/g2048
for i in 0 1 2 3; do
  if [ "$i" -gt 0 ]; then
    F=$S/opt3/f11pi_A$i.txt; w=0
    until grep -q -E "^written as [0-9]+ pool files" "$F" 2>/dev/null; do
      sleep 60; w=$((w + 1))
      if [ $w -gt 480 ]; then echo "chain: no pass A $i after 8 h, stop $(date +%H:%M)"; exit 1; fi
    done
    n=$(grep -m1 -E "^[0-9]+ boards without a live move" "$F" | awk '{print $1}')
    echo "chain: pass A $i: $n boards without a live move ($(date +%H:%M))"
    if [ "$n" -lt 3000000 ]; then echo "chain: under 3M, data's final step follows, nothing more here"; exit 0; fi
  fi
  k=$(ls "$D"/pool"${i}"_*.bin 2>/dev/null | wc -l)
  if [ "$k" -eq 0 ]; then echo "chain: no pool $i files"; exit 1; fi
  echo "chain: batch $i, $k pool files, $(( $(cat "$D"/pool"${i}"_*.bin | wc -c) / 8 )) boards ($(date +%H:%M))"
  runs/qrun.sh speed 1 4 --timed --gpu 700 --gshared f94:5800 --value 64 --env BATCH=$i --env PIDIR=f11pi -- bash "$A/blpi.sh" 0 $((k - 1))
  miss=0
  for p in "$D"/pool"${i}"_*.bin; do
    o=$(dirname "$p")/blist$(basename "$p" .bin | cut -c5-).txt
    [ -s "$o" ] || miss=$((miss + 1))
  done
  if [ $miss -ne 0 ]; then echo "chain: batch $i incomplete ($miss files missing), stop $(date +%H:%M)"; exit 1; fi
  touch "$D/blist$i.done"
  echo "chain: blist$i.done ($(date +%H:%M)): $(cat "$D"/blist"${i}"_*.txt | wc -l) lines, $(cat "$D"/blist"${i}"_*.txt | awk '$4==9' | wc -l) with MOVE 9"
done

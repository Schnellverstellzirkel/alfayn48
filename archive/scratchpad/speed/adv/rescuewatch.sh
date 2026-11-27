#!/bin/bash
# rescuewatch.sh (architecture agent 2026-11-27 05:30): every 60 s, find a stack5 headline chunk that is stuck on the card ALONE
# (its part log ends in "cuda: no room on the card for N bytes; waiting" for over 120 s, and no other luck client is on the card),
# so it cannot fit next to the f94 server and every card try of it fails; queue rescue.sh SEED F once (CPU path, same bytes,
# value 67.06). Seed 4 chunk 2750 and seed 5 chunk 500 (1952 MiB held, 64 MiB more) were queued by hand at 05:23 and 05:26.
# Each queued chunk is listed in $A/rescue/LIST (coordinator 05:35). Stops on $A/rescue/STOP or when every seed has its 4000-of line.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
while [ ! -f $A/rescue/STOP ]; do
  left=0
  for s in 4 5 1 3; do grep -q "^pairtest stack5_empty_$s: 4000 of" $A/stack5_$s.txt 2>/dev/null && continue; left=1
    D=$M/pairtest/stack5_empty_$s; L=$(ls -t $D/t_c*.part.log 2>/dev/null | head -1); [ -n "$L" ] || continue
    F=$(basename $L .part.log); F=${F#t_c}; [ -f $D/t_c$F.out ] && continue; [ -f $A/rescue/s${s}_c$F.txt ] && continue
    tail -1 $L | grep -qE '^cuda: no room on the card for [0-9]+ bytes; waiting' || continue
    [ $(( $(date +%s) - $(stat -c %Y $L) )) -gt 120 ] || continue
    n=$(timeout 20 nvidia-smi --query-compute-apps=pid --format=csv,noheader 2>/dev/null | while read p; do ps -o args= -p $p | grep -c '/luck'; done | paste -sd+ | bc)
    [ "${n:-0}" = 1 ] || continue
    echo "$(date +%H:%M) rescuewatch: seed $s chunk $F stuck alone on the card ($(tail -1 $L | cut -c1-70)); CPU rescue queued at 67.06"
    echo "seed $s chunk $F queued $(date +%H:%M) by rescuewatch (CPU path), result in $A/rescue/s${s}_c$F.txt" >> $A/rescue/LIST
    for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
    setsid nohup runs/qrun.sh speed 2 8 --timed --gpu 0 --shared f94:6 --value 67.06 --est 1500 -- bash $A/rescue.sh $s $F > $A/rescue/s${s}_c$F.txt 2>&1 < /dev/null &
  done
  [ $left = 0 ] && { echo "$(date +%H:%M) rescuewatch: every seed has read; stop"; exit 0; }
  sleep 60
done
echo "$(date +%H:%M) rescuewatch: STOP file; stop"

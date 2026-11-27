#!/bin/bash
# data agent 2026-11-26 06:30 (f11pi_wait.sh with the count read from the line that starts with it): driver of the late free11 window iteration. For i = 1, 2, ...: wait for architecture's marker
# f11pi/blist(i-1).done (the BLIST batch of pool(i-1) landed as f11pi/blist(i-1)_NNN.txt), then pass A of i (new pool(i) files); when
# fewer than 3M boards lack a live move (or at i = 4) the final step (exact leaves, strict evaluation, certified store).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f11pi
cd /home/amipo/workspace/Glass-of-water/g2048
for i in 1 2 3 4; do
  until [ -f $D/blist$((i-1)).done ]; do sleep 60; done; echo "$(date +%H:%M) batch $((i-1)) landed, pass A $i"
  bash runs/qrun.sh data 4 11 --est 420 --value 72 -- bash $S/f11pi_A.sh $i > $S/f11pi_A$i.txt 2>&1
  n=$(grep -m1 -E "^[0-9]+ boards without a live move" $S/f11pi_A$i.txt | awk '{print $1}'); [[ "$n" =~ ^[0-9]+$ ]] || { echo "$(date +%H:%M) pass A $i failed"; exit 1; }
  echo "$(date +%H:%M) pass A $i: $n boards without a live move"
  if [ $n -lt 3000000 ] || [ $i -eq 4 ]; then echo "$(date +%H:%M) final step $i"; bash runs/qrun.sh data 7 11 --est 3600 --value 72 -- bash $S/f11pi_final.sh $i > $S/f11pi_final$i.txt 2>&1; echo "$(date +%H:%M) final step $i ended"; exit 0; fi
done

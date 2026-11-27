#!/bin/bash
# Distillation limited to the student's best moves (G2048_FVITOP). First the control: only the move it takes (the
# prediction is no change). Then the move it takes and its runner-up, stopped early if the player collapses.
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math
runs/fvi.sh fvi3 $N/combo_w64b.bin 0.000015625 480 470 4096 G2048_FVITOP=1
python3 runs/liverate.py runs/fvi3.log 30 | tail -n 17 > eval/fvi3_live.txt
runs/fvi.sh fvi4 $N/combo_w64b.bin 0.000015625 2700 600,1500,2690 4096 G2048_FVITOP=2 &
W=$!
( until [ "$(tail -n 1 runs/fvi4.log 2>/dev/null | cut -d, -f1 | grep -E '^[0-9]+$' || echo 0)" -ge 425 ]; do sleep 10; kill -0 $W 2>/dev/null || exit; done
  R=$(python3 runs/liverate.py runs/fvi4.log 60 | awk '/ 360-    420 s/ { print int($(NF - 4)) }')
  echo "guard: rate in 360 to 420 s is ${R}%" >> eval/fvi4_live.txt
  if [ "${R:-0}" -lt 10 ]; then P=$(ps -eo pid,args | awk '$2 == "target/release/train_gpu" && $3 == "fvi4" { print $1 }'); [ -n "$P" ] && kill $P; echo "guard: stopped fvi4" >> eval/fvi4_live.txt; fi ) &
wait $W
python3 runs/liverate.py runs/fvi4.log 60 | tail -n 50 >> eval/fvi4_live.txt
echo "fvi chain done"

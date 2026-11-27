#!/bin/bash
# 2026-11-07: f47oi flat at 16.6-18.9% (32768, greedy) for 4 h at rate 0.0003125.
# main8 went 4.6% -> 16.4% within 1 h of its 10x rate drop (TDL2048 schedule), so f47oi gets the same 10x step.
cd /home/amipo/workspace/Glass-of-water/g2048
W=weights/f47oi.bin; L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
m0=$(stat -c %Y $W)
while [ "$(stat -c %Y $W)" = "$m0" ]; do sleep 5; done
sleep 20   # let the 4 GB write finish
kill 313853; while kill -0 313853 2>/dev/null; do sleep 1; done
cp $W weights/f47oi_e1.bin
echo "step at $(date +%H:%M:%S)"
G2048_NET=4x7 flock -s $L target/release/train_gpu f47oi 200000 65536 0.00003125 > runs/f47oi_r3.log 2>&1

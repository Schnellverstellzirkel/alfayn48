#!/bin/bash
# wait for train_gpu's next 10-minute save of n4x7, stop it, then fine-tune a copy at alpha/10
cd /home/amipo/workspace/Glass-of-water/g2048
t0=$(stat -c %Y weights/n4x7.bin)
while [ $(stat -c %Y weights/n4x7.bin) -eq $t0 ]; do sleep 5; done
while [ $(( $(date +%s) - $(stat -c %Y weights/n4x7.bin) )) -lt 30 ]; do sleep 5; done   # the 4 GB write is done once the file stops changing for 30 s
for p in $(ps aux | grep -E 'chain_4x7.sh|train_gpu n4x7' | grep -v grep | awk '{print $2}'); do kill $p; done
sleep 5
cp weights/n4x7.bin weights/fine4x7.bin
G2048_NET=4x7 flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock target/release/train_gpu fine4x7 43200 65536 0.00031 > runs/fine4x7.log 2>&1

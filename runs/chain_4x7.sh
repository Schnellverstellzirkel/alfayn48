#!/bin/bash
# wait for the first 4x7 hour to end and save, then keep training it for 12 more hours (weights saved every 10 min)
cd /home/amipo/workspace/Glass-of-water/g2048
while ps aux | grep "train_gpu n4x7" | grep -v grep | grep -v flock | grep -v chain > /dev/null; do sleep 20; done
G2048_NET=4x7 flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock target/release/train_gpu n4x7 43200 65536 0.0031 > runs/n4x7_part2.log 2>&1

#!/bin/bash
# Every hour: freeze each training run's weights and play 2000 greedy games on fixed seeds (paired across time).
cd /home/amipo/workspace/Glass-of-water/g2048
while true; do
  for spec in "f47oi 4x7" "main8 8x6"; do
    set -- $spec
    [ -f weights/$1.bin ] || continue
    while [ $(( $(date +%s) - $(stat -c %Y weights/$1.bin) )) -lt 20 ]; do sleep 5; done
    T=$(date +%m%d_%H%M); cp weights/$1.bin eval/ckpt_tmp.bin
    line=$(target/release/eval eval/ckpt_tmp.bin $2 2000 1000000 1 --out eval/ckpt_${1}_$T.csv 2>/dev/null | sed -n 2p)
    echo "$T $1 $line" >> eval/curve.txt
  done
  rm -f eval/ckpt_tmp.bin
  sleep 3600
done

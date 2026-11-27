#!/bin/bash
# after the 5s6 test, run 5 plies with 6 on boards with at most 1 empty cell (same 500 games)
cd /home/amipo/workspace/Glass-of-water/g2048
until grep -q 32768 eval/combo_5s6.txt 2>/dev/null; do sleep 60; done
G2048_GPUPLY=4 flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock nice -n 5 target/release/eval eval/main8_combo.bin 8x6 500 2000000 5e1_6 --gpu --out eval/combo_5e1_6.csv > eval/combo_5e1_6.txt 2> eval/combo_5e1_6.err

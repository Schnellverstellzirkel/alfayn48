#!/bin/bash
# data agent 2026-11-27 10:50 (coordinator 10:30: peak 14 GB or less): the sq8y probe re-solve of sq8y_probe.sh, run by blku_mm, which keeps
# two slices in RAM and reads the layer s+4 through a map of a spill file (same library passes, same values). Probe pool 408,865 boards
# (sq8y_probe.sh's 405,903 plus Lean's 887 u8x entries and the 2,962 spawn children of their afterstates).
cd /home/amipo/workspace/Glass-of-water/g2048
RAYON_NUM_THREADS=6 /usr/bin/time -f "%e s %M KB" target/release/blku_mm 8 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/chain/sq8y_arrpool.bin --smin 32640 --min 10 --dup 10 --hcap 160 --u16 --spill /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/chain/spill --probe /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/chain/probe_sq8y.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/chain/sq8y_probe_vals.txt

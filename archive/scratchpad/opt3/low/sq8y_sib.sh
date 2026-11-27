#!/bin/bash
# data agent 2026-11-27 13:40 (coordinator 13:00, part 2): sq8y exact values on the sibling leaves of every 32640 entry's last two
# decisions (repr_lowent leaves, depth 2 and 3), the boards not already in chain/sq8y_probe_vals.txt. blku_mm, as sq8y_probe_mm.sh.
cd /home/amipo/workspace/Glass-of-water/g2048
RAYON_NUM_THREADS=6 /usr/bin/time -f "%e s %M KB" target/release/blku_mm 8 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/chain/sq8y_arrpool.bin --smin 32640 --min 10 --dup 10 --hcap 160 --u16 --spill /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/chain/spill --probe /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/low/sib_pool.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/low/sq8y_sib_vals.txt

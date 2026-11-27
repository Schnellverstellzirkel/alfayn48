#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for k in vstar roll1; do for n in 1e4 1e5 1e6; do python3 fit.py fit_states.tsv $k $n 1 fw_${k}_${n}.bin; done; done
python3 fit.py fit_states.tsv roll8 1e5 1 fw_roll8_1e5.bin

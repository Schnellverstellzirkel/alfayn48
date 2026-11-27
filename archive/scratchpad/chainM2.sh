#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_full_e22_r3.log ]; do sleep 20; done
runs/qrun.sh net 4 3 -- bash $S/td/rdp.sh full_e32_r6 500 77 $(cat $S/td/BE32.txt) --ltab $S/td/e32_r6_f.bin > $S/td/rdp_full_e32_r6.log 2>&1

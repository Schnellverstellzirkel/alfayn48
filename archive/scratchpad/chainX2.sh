#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rdp_p14_e40r2_avg.log ]; do sleep 20; done
runs/qrun.sh net 2 3 -- bash $S/td/rdp.sh full_e40_s78 500 78 $(cat $S/td/BE40.txt) --ltab $S/td/e40_f.bin > $S/td/rdp_full_e40_s78.log 2>&1

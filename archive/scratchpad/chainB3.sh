#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/gte_e40Rt.log ]; do sleep 20; done
L=$(cat $S/td/LE40R.txt); RAYON_NUM_THREADS=1 nice -n 19 target/release/tdlines $S/td/e40Rt_r6_f.bin 0 1 $L --load $S/td/e40Rt.bin.r6 > /dev/null 2>&1
runs/qrun.sh net 2 8 -- bash $S/td/rdp.sh p14_e40Rt_r6 500 77 $(cat $S/td/BE40R.txt) --ltab $S/td/e40Rt_r6_f.bin --pool $S/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14 > $S/td/rdp_p14_e40Rt_r6.log 2>&1

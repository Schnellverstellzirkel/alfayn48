#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rd_first.log ]; do sleep 15; done
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh ls1 2000 77 3 --v 31 --ltab $S/td/ls1.bin > $S/td/rd_ls1.log 2>&1
runs/qrun.sh net 2 1 -- bash -c "target/release/tdlines $S/td/ls2.bin 200000 2 --squares --ahead2 --report 20000; target/release/tdlines $S/td/l2.bin 200000 2 --ahead2 --report 20000" > $S/td/train2.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh ls2 2000 77 3 --v 31 --ltab $S/td/ls2.bin > $S/td/rd_ls2.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh l2 2000 77 3 --v 31 --ltab $S/td/l2.bin > $S/td/rd_l2.log 2>&1

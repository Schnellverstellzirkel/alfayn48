#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rd_ls1.log ]; do sleep 15; done
runs/qrun.sh net 2 1 -- bash -c "target/release/tdlines $S/td/lsr.bin 400000 3 --squares --restart 0.5 --report 40000; target/release/tdlines $S/td/lr.bin 400000 3 --restart 0.5 --report 40000" > $S/td/train_r.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsr 2000 77 3 --v 31 --ltab $S/td/lsr.bin > $S/td/rd_lsr.log 2>&1
runs/qrun.sh net 2 1 -- bash -c "target/release/tdlines $S/td/ls2r.bin 200000 4 --squares --ahead2 --restart 0.5 --report 20000" > $S/td/train_2r.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh ls2r 2000 77 3 --v 31 --ltab $S/td/ls2r.bin > $S/td/rd_ls2r.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lr 2000 77 3 --v 31 --ltab $S/td/lr.bin > $S/td/rd_lr.log 2>&1

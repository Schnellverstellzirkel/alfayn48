#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rd_lsps.log ]; do sleep 15; done
runs/qrun.sh net 2 1 --smt -- target/release/rails 2000 500 --v 30 --ahead 3 --no4 2 --msmooth 1000 --dumpboards $S/td/rails_boards.bin --dumpevery 20 --dumpmin 10 > $S/td/dump.log 2>&1
runs/qrun.sh net 2 2 -- bash -c "target/release/tdlines $S/td/lsd.bin 600000 8 --squares --restart 0.5 --pool $S/td/rails_boards.bin --report 60000; target/release/tdlines $S/td/lsds.bin 600000 9 --squares --stages 11,12,13 --restart 0.5 --pool $S/td/rails_boards.bin --report 60000" > $S/td/train_d.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsds 2000 77 3 --v 31 --ltab $S/td/lsds.bin --lstages 11,12,13 > $S/td/rd_lsds.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsd 2000 77 3 --v 31 --ltab $S/td/lsd.bin > $S/td/rd_lsd.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsp_s100 2000 77 3 --v 31 --ltab $S/td/lsp_s100.bin > $S/td/rd_lsp_s100.log 2>&1

#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/train_2r.log ]; do sleep 15; done
runs/qrun.sh net 2 2 -- target/release/tdlines $S/td/lsp.bin 400000 5 --squares --restart 0.5 --pool /mnt/steamlibrary/g2048math/pools/trace_f94_3ply_empty.bin --report 40000 > $S/td/train_p.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh lsp 2000 77 3 --v 31 --ltab $S/td/lsp.bin > $S/td/rd_lsp.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh ls2r 2000 77 3 --v 31 --ltab $S/td/ls2r.bin > $S/td/rd_ls2r.log 2>&1
runs/qrun.sh net 2 2 -- target/release/tdlines $S/td/ls2p.bin 200000 6 --squares --ahead2 --restart 0.5 --pool /mnt/steamlibrary/g2048math/pools/trace_f94_3ply_empty.bin --report 20000 > $S/td/train_2p.log 2>&1
runs/qrun.sh net 2 1 --smt -- bash $S/td/rd.sh ls2p 2000 77 3 --v 31 --ltab $S/td/ls2p.bin > $S/td/rd_ls2p.log 2>&1

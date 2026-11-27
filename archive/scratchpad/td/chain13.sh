#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rd_all5_r2.log ]; do sleep 20; done
runs/qrun.sh net 2 1 --smt -- target/release/rails 500 900 --v 31 --ltab $S/td/all5_s4_r2.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 --ahead 3 --no4 2 --dumpboards $S/td/own_boards.bin --dumpevery 20 --dumpmin 10 > $S/td/dump_own.log 2>&1
runs/qrun.sh net 1 2 -- target/release/tdlines $S/td/lsps_ft2.bin 20000 51 --squares --stages 11,12,13 --load $S/td/lsps_raw.bin --tiles 2 --beta 0.1 --restart 0.5 --pool /mnt/steamlibrary/g2048math/pools/trace_f94_3ply_empty.bin --rounds 4 --report 5000 --eval 400 --ahead 2 --evalsums > $S/td/lsps_ft2.log 2>&1

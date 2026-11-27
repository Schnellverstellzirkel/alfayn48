#!/bin/bash
# after the screening: the four-stage lines and squares table (1-ply learning) continued with learning games played two tiles ahead
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/screen.log ]; do sleep 20; done
runs/qrun.sh net 1 2 -- target/release/tdlines $S/td/lsps_ft2.bin 20000 51 --squares --stages 11,12,13 --load $S/td/lsps_raw.bin --tiles 2 --beta 0.1 --restart 0.5 --pool /mnt/steamlibrary/g2048math/pools/trace_f94_3ply_empty.bin --rounds 4 --report 5000 --eval 400 --ahead 2 --evalsums > $S/td/lsps_ft2.log 2>&1

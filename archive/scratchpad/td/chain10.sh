#!/bin/bash
# after the four-tile reading: five shapes with four stages, 1.2 million games in 4 rounds, the trainer's reading after each round
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/rd_lsps_a4.log ]; do sleep 20; done
runs/qrun.sh net 2 2 -- target/release/tdlines $S/td/all5_s4.bin 1200000 41 --shapes lines,squares,L,T,S --stages 11,12,13 --restart 0.5 --pool /mnt/steamlibrary/g2048math/pools/trace_f94_3ply_empty.bin --rounds 4 --report 300000 --eval 400 --ahead 2 --evalsums > $S/td/all5_s4.log 2>&1

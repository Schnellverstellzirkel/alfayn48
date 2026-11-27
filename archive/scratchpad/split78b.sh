#!/bin/bash
# split78b.sh TAG "RAILS ARGS": one table from the arrival boards of the common first stage
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
n=$(( $(stat -c %s $S/sp78_a/stage1.arr) / 8 ))
bash runs/speed_split_rails.sh target/release/rails $S/sp78_$1 $n 178 "s24576:1 s28672:3 s30720:3 s31744:3 e15:3" $S/sp78_a/stage1.arr "$2 --ahead 6 --pcut 1e-2" > $S/sp78_$1.log 2>&1

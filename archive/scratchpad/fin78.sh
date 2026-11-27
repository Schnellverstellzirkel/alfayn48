#!/bin/bash
# fin78.sh TAG JOB CORES RAM "RAILS ARGS": when the second stop of the staged reading is in, stop the staged script (its later stops multiply the games by 27) and play every arrival board of the second stop once to the 32768
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q 'stage 2 (s28672)' $S/sp78_$1.log 2>/dev/null; do sleep 15; done
cp $S/sp78_$1/stage2.arr $S/sp78_$1_stage2.arr; cp $S/sp78_$1.log $S/sp78_$1_two.log
python3 runs/q.py cancel $2 > /dev/null 2>&1
n=$(( $(stat -c %s $S/sp78_$1_stage2.arr) / 8 ))
runs/qrun.sh net $3 $4 -- target/release/rails $n 378 $5 --ahead 6 --pcut 1e-2 --pool $S/sp78_$1_stage2.arr --stopat 15 > $S/sp78_$1_fin.out 2>&1

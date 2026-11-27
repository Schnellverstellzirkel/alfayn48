#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_rluck2; O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rl; V="--v 30 --ahead 6 --pcut 1e-2"
/usr/bin/time -f "%U CPU s" $R 400 31 $V --stopat 14 --arrivals $O/v30_A.arr --gamelist $O/v30_A.list > $O/v30_A.out 2> $O/v30_A.err
n=$(( $(stat -c %s $O/v30_A.arr) / 8 ))
/usr/bin/time -f "%U CPU s" $R $(( 8 * n )) 32 $V --pool $O/v30_A.arr --poolrep 8 --lwin 15 --gamelist $O/v30_B.list > $O/v30_B.out 2> $O/v30_B.err

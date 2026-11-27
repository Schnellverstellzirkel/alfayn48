#!/bin/bash
# prof1.sh (architecture agent, 2026-11-24): flat perf profile of one card client (live conf, luck_v23), 500 games of split28672 seed 51,
# on the job's 2 threads of one core. Then the same run without perf for the rate and the bytes.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; P=$M/pools/own/split28672.bin
echo "job cpus $(taskset -pc $$ | awk -F': ' '{print $2}'), start $(date +%H:%M:%S)"
t0=$(date +%s); /usr/bin/time -f "%e %U %S" -o $N/prof1_P.tm env PLAYER_BIN=$N/perfwrap.sh PERFOUT=$N/prof1.data bash runs/player.sh 500 51 $N/prof1_P.out $P > /dev/null 2>&1
echo "perf run: wall $(( $(date +%s) - t0 )) s, $(grep -o '[0-9.]* s since the GPU was ready' $N/prof1_P.log | head -1), time $(cat $N/prof1_P.tm)"
t0=$(date +%s); /usr/bin/time -f "%e %U %S" -o $N/prof1_Q.tm bash runs/player.sh 500 51 $N/prof1_Q.out $P > /dev/null 2>&1
echo "plain run: wall $(( $(date +%s) - t0 )) s, $(grep -o '[0-9.]* s since the GPU was ready' $N/prof1_Q.log | head -1), time $(cat $N/prof1_Q.tm)"
cmp -s $N/prof1_P.out $N/prof1_Q.out && echo "same bytes" || echo "DIFFERENT bytes"
echo "slot exit $(date +%H:%M)"

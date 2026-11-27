#!/bin/bash
# data agent 2026-11-25: repr_freesolve3 from 562 of our free12 arrivals.
# (1) probes for tech A: merged state plays its heaviest real board, 4 rounds of bounded RTDP growth (lambda 1/16), floor 2^-26
#     (2^-25 if round 0 passes the cap); probes = the 24 parting afterstates, extra roots = their 12 boards with every move.
# (2) round 0 only, no extras, a 2x2 of the two old choices: f94 ties (first direction / least afterstate key) and the board a merged
#     state keeps (first after an unstable sort / heaviest contribution). first+first must give repr_freeclos's 50,353,877 decisions;
#     first+key is repr_freesolve2 (passed 110M).
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_roots10.bin; X=/usr/bin/time; F="%e s %M KB"
echo "=== (1) probes, floor 2^-26"
FREE_PROBE=/mnt/steamlibrary/g2048math/techA/cross/split/parting_after.txt FREE_EXTRA=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/parting_boards.bin CLOS_FLOOR=26 FREE_LAMBDA=0.0625 FREE_ROUNDS=4 FREE_RMAX=100000000 $X -f "$F" target/release/repr_freesolve3 $R 100000 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12solve5_p26.txt 2>&1; grep -v "^  round" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12solve5_p26.txt
if grep -q "^round 0: the closure passed" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12solve5_p26.txt; then echo "=== (1b) probes, floor 2^-25"
FREE_PROBE=/mnt/steamlibrary/g2048math/techA/cross/split/parting_after.txt FREE_EXTRA=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/parting_boards.bin CLOS_FLOOR=25 FREE_LAMBDA=0.0625 FREE_ROUNDS=4 FREE_RMAX=100000000 $X -f "$F" target/release/repr_freesolve3 $R 100000 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12solve5_p25.txt 2>&1; grep -v "^  round" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12solve5_p25.txt; fi
for c in "first first" "key first" "first heavy" "key heavy"; do set -- $c; echo "=== (2) ties $1, kept board $2"
  env $( [ $1 = first ] && echo FREE_TIE=first ) $( [ $2 = first ] && echo FREE_REP=first ) CLOS_FLOOR=26 FREE_ROUNDS=1 FREE_RMAX=100000000 $X -f "$F" target/release/repr_freesolve3 $R 100000 2>&1 | grep -v "^  round [0-9]* layer \(64\|192\|320\|448\|576\|704\|832\|960\) " | cut -c1-330; done

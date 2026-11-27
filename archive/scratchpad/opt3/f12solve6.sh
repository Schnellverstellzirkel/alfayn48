#!/bin/bash
# data agent 2026-11-25 20:55: repr_freesolve3 from 562 of our free12 arrivals at 2^-26 (requeue of f12solve5, killed at 4 GB in round 1:
# the growth frontier was not bounded by FREE_RMAX). Now FREE_RMAX 6e7 caps R, FREE_LMAX 1e7 caps the pending frontier, a later round
# retries with lambda / 4, the old policy is freed before the solve. Peak about 26-33 B a state + 16 B a previous decision + 40 B pending: 3.3 GB.
# (A) round 0, no extras: the 2x2 of f94 ties (first direction / least afterstate key) and kept board (first after an unstable sort /
#     heaviest contribution). first+first must give repr_freeclos's 50,353,877 decisions; key+first is repr_freesolve2 (passed 110M).
# (B) tech A's probes: 24 parting afterstates, extra roots = their 12 boards with every move, 4 rounds, growth from lambda 1/16.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
export FREE_RMAX=60000000 FREE_LMAX=10000000 CLOS_FLOOR=26
R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_roots10.bin
for c in "first first" "key heavy" "first heavy" "key first"; do set -- $c; echo "=== (A) ties $1, kept board $2"
  env $( [ $1 = first ] && echo FREE_TIE=first ) $( [ $2 = first ] && echo FREE_REP=first ) FREE_ROUNDS=1 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve3 $R 100000 2>&1 | grep -v "^  round [0-9]* layer \(64\|192\|320\|448\|576\|704\|832\|960\) " | cut -c1-330; done
echo "=== (B) probes"
FREE_PROBE=/mnt/steamlibrary/g2048math/techA/cross/split/parting_after.txt FREE_EXTRA=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/parting_boards.bin FREE_LAMBDA=0.0625 FREE_ROUNDS=4 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve3 $R 100000 2>&1 | grep -v "^  round" | cut -c1-330

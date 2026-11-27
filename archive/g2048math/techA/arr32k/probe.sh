#!/bin/bash
# probe.sh KEYS OUT (tech A 2026-11-26): solve A again (data's command of probeA_eps.sh: uni8q's list, from 32512, scap 32848, dup 10,
# u16) and its exact values on the boards of KEYS (u64): the leaves at 32512 of the line solves that the cut files do not hold.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
B=/home/amipo/workspace/Glass-of-water/g2048/target/release/repr_probeu
cd /home/amipo/workspace/Glass-of-water/g2048
/usr/bin/time -f "%e s %M KB" $B 8 $S/listA_uni8q.bin --smin 32512 --min 1 --dup 10 --scap 32848 --u16 --probe $1 $2 2>&1 | grep -v "^   fami\|tile sum"

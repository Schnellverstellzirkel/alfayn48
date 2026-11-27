#!/bin/bash
# data agent 2026-11-27 09:35 (coordinator 09:20, options 1 and 2): re-solve of sq8y for exact values only (no --maskout, the live
# blk/sq8y is not touched). The 11-17 command (jobs.json, name sq8y) built its list from five trace pools, four of which are gone; here
# the pool is sq8y's own arr.bin, each of its 5,271 arrangements 10 times as a board at 32640+ (sq8y_arrpool.bin), --min 10, no ring.
# Check: the list must hold 5,271 arrangements and 1.78e11 states, and the probe of first_32640p.bin must equal 11-17's sq8y_vals.txt.
# Probe pool (probe_sq8y.bin, 405,903 boards): option 1's border at 32640 (397,955), stack5's 214 entries, first_32640p (3,490),
# Lean's base-trace entries (lean_sq/entry32640.bin, 50,948).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/chain
cd /home/amipo/workspace/Glass-of-water/g2048
RAYON_NUM_THREADS=6 /usr/bin/time -f "%e s %M KB" target/release/blku 8 $S/sq8y_arrpool.bin --smin 32640 --min 10 --dup 10 --hcap 160 --u16 --probe $S/probe_sq8y.bin $S/sq8y_probe_vals.txt

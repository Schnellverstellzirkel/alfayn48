#!/bin/bash
# data agent 2026-11-27 09:55: after the sq8y probe re-solve: checks, per-entry values for Lean, then option 1's chained re-solve.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; C=$S/chain
cd /home/amipo/workspace/Glass-of-water/g2048
until grep -q " KB$\|panicked\|Killed\|terminated" $C/sq8y_probe.log 2>/dev/null; do sleep 30; done; grep -E "probe|states|KB|panicked" $C/sq8y_probe.log | cut -c1-300
bash runs/qrun.sh data 1 3 --est 60 --value 63 -- python3 $C/after_probe.py $S
bash runs/qrun.sh data 2 6 --est 900 --value 63 -- env RAYON_NUM_THREADS=2 /usr/bin/time -f "%e s %M KB" target/release/repr_chain $S/cut32512_eps9999_A.bin $S/cut32512_epsfringe_A.bin $C/sq8y_probe_vals.txt /mnt/steamlibrary/g2048math/pools/our32512.bin /mnt/steamlibrary/g2048math/blkz/uni8q $C/chain32512_roots.txt 2>&1 | cut -c1-500

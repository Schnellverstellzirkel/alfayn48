#!/bin/bash
# data agent 2026-11-24: one st14 sizing run: closure on st14pool with list min $1 (all roots, K 2^20), chain dump at 2^-33, then the chained cut, then the dump is deleted
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/chain_min$1
bash $S/st14clos3.sh $1 1048576 $S/st14_roots_perm.bin $D:33 > $S/st14clos_min$1.txt 2>&1
/usr/bin/time -f "%e s %M KB" /home/amipo/workspace/Glass-of-water/g2048/target/release/repr_chaincut $D > $S/st14chain_min$1.txt 2>&1
du -sh $D >> $S/st14chain_min$1.txt; rm -rf $D

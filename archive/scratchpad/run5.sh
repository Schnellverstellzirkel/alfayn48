#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q "== done4" $S/results4.log; do sleep 3; done
B=/home/amipo/workspace/Glass-of-water/g2048/target/release/aggbench
export HUGE=1
run() { timeout 170 taskset -c 2,3 "$@" || echo "FAILED $*"; }
echo "== P pfb"
PFB=64 run $B look lppf 1e8 rand; PFB=32 run $B look lppf 1e8 rand; PFB=32 run $B look lppf 1e7 rand
PFB=32 run $B agg lppf 1e8 rand; PFB=64 run $B agg lppf 1e8 rand
run $B look lppart 1e8 rand; run $B look lppart 1e8 clus
echo "== done5"

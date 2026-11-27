#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q "== done3" $S/results3.log; do sleep 3; done
B=/home/amipo/workspace/Glass-of-water/g2048/target/release/aggbench
export HUGE=1
run() { timeout 170 taskset -c 2,3 "$@" || echo "FAILED $*"; }
echo "== S agg"
run $B agg st12 1e8 rand 13; run $B agg st12 1e8 rand 14; run $B agg st12 1e8 rand 11
run $B agg st12 1e7 rand 9; run $B agg st12 1e7 rand 10
echo "== done4"

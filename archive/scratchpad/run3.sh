#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q "== done2" $S/results2.log; do sleep 3; done
B=/home/amipo/workspace/Glass-of-water/g2048/target/release/aggbench
export HUGE=1
run() { timeout 170 taskset -c 2,3 "$@" || echo "FAILED $*"; }
echo "== R agg"
for rep in 1 2; do for m in st12 phwc lppf sort lsd11; do run $B agg $m 1e8 rand; done; done
echo "== R look"
for rep in 1 2; do for m in lppf qt smj; do run $B look $m 1e8 rand; done; done
echo "== done3"

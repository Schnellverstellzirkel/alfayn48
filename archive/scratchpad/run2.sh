#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until grep -q "== done" $S/results.log; do sleep 3; done
B=/home/amipo/workspace/Glass-of-water/g2048/target/release/aggbench
export HUGE=1
run() {
  for t in 1 2 3 4 5 6; do
    av=$(awk '/MemAvailable/ {print int($2/1048576)}' /proc/meminfo)
    [ "$av" -ge 5 ] && break
    echo "WAIT mem available ${av}G"; sleep 10
  done
  timeout 170 taskset -c 2,3 "$@" || echo "FAILED $*"
}
echo "== H agg 1e8 rand"
run $B agg st12 1e8 rand; run $B agg st12 1e8 rand 8; run $B agg st12 1e8 rand 10
for m in phwc lppf lp sort lsd8r12 lsd11 pkwcs fxcap psort; do run $B agg $m 1e8 rand; done
PFB=32 run $B agg lppf 1e8 rand; PFB=8 run $B agg lppf 1e8 rand; run $B agg lppf 1e8 rand 80
echo "== H agg 1e8 clus"
for m in st12 lppf sort lsd11 pkwcs; do run $B agg $m 1e8 clus; done
echo "== H agg 1e7"
for m in st12 phwc lppf lp sort lsd11 lsd8r12 pkwcs fxcap; do run $B agg $m 1e7 rand; done
for m in st12 lppf sort lsd11; do run $B agg $m 1e7 clus; done
echo "== H look 1e8 rand"
for m in lppf lp qt lppart smj rixpf; do run $B look $m 1e8 rand; done
PFB=32 run $B look lppf 1e8 rand; run $B look lppf 1e8 rand 80
for m in bs eyt; do NP=1e7 run $B look $m 1e8 rand; done
echo "== H look 1e7 rand"
for m in lppf lp qt lppart smj rixpf; do run $B look $m 1e7 rand; done
for m in bs eyt; do NP=1e7 run $B look $m 1e7 rand; done
echo "== H look clus"
for m in lppf qt smj; do run $B look $m 1e8 clus; run $B look $m 1e7 clus; done
echo "== done2"

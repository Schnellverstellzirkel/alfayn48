#!/bin/bash
B=/home/amipo/workspace/Glass-of-water/g2048/target/release/aggbench
run() { # waits for memory, then runs pinned
  for t in 1 2 3 4 5 6; do
    av=$(awk '/MemAvailable/ {print int($2/1048576)}' /proc/meminfo)
    [ "$av" -ge 5 ] && break
    echo "WAIT mem available ${av}G"; sleep 10
  done
  timeout 170 taskset -c 2,3 "$@" || echo "FAILED $*"
}
echo "== agg 1e7"
for d in rand clus; do for m in std fx fxcap lp lppf sort psort lsd8 lsd11 lsd8r12 ph phwc pk pkwc pkwcs pkwcr phwcs; do run $B agg $m 1e7 $d; done; run $B agg lppf 1e7 $d 80; run $B agg phwc 1e7 $d 8; done
echo "== agg 1e8 rand"
for m in lppf lp phwc ph pkwc pkwcs lsd8 lsd11 lsd8r12 fx fxcap sort psort pkwcr phwcs pk std; do run $B agg $m 1e8 rand; done
run $B agg lppf 1e8 rand 80; run $B agg phwc 1e8 rand 8; run $B agg phwc 1e8 rand 14
HUGE=1 run $B agg lppf 1e8 rand; HUGE=1 run $B agg phwc 1e8 rand; HUGE=1 run $B agg lsd8 1e8 rand; HUGE=1 run $B agg lsd11 1e8 rand
echo "== agg 1e8 clus"
for m in lppf phwc pkwc pkwcs lsd8 lsd11 fx sort; do run $B agg $m 1e8 clus; done
echo "== look 1e7"
for d in rand clus; do
  for m in bs bsl eyt; do NP=1e7 run $B look $m 1e7 $d; done
  for m in rix rixpf lp lppf lppart smj qt; do run $B look $m 1e7 $d; done
  run $B look rix 1e7 $d 16; run $B look lppf 1e7 $d 80
done
echo "== look 1e8 rand"
for m in lppf qt smj lppart lp rixpf rix; do run $B look $m 1e8 rand; done
run $B look lppf 1e8 rand 80
HUGE=1 run $B look lppf 1e8 rand; HUGE=1 run $B look qt 1e8 rand
for m in bs eyt bsl; do NP=1e7 run $B look $m 1e8 rand; done
echo "== look 1e8 clus"
for m in lppf qt smj rixpf; do run $B look $m 1e8 clus; done
NP=1e7 run $B look bs 1e8 clus
echo "== bytes"
for s in 1e7 1e8; do for d in rand clus; do run $B bytes $s $d; done; done
echo "== done"

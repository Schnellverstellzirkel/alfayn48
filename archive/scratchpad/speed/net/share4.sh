#!/bin/bash
# private against shared at the same time on two cores (same load for both), twice with the cores swapped; plain and the rule
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; export RAYON_NUM_THREADS=1
c=($(python3 -c "import os; print(' '.join(map(str, sorted(os.sched_getaffinity(0)))))"))
for r in 1 2; do
  if [ $r = 1 ]; then a=${c[0]}; b=${c[1]}; else a=${c[1]}; b=${c[0]}; fi
  G2048_NETSHARE=0 LUCK=$N/luck_share taskset -c $a $N/deep2.sh cc${r}_pv 48 3 & LUCK=$N/luck_share taskset -c $b $N/deep2.sh cc${r}_sh 48 3 & wait
  G2048_NETSHARE=0 LUCK=$N/luck_share taskset -c $a $N/deep2.sh cc${r}_pvd 16 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 & LUCK=$N/luck_share taskset -c $b $N/deep2.sh cc${r}_shd 16 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 & wait
done

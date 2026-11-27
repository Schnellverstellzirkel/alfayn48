#!/bin/bash
# the shared network: same bytes (plain, rule, both with --fold), then private against shared paired in time, then two at once
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.2"; export RAYON_NUM_THREADS=1
LUCK=$N/luck_share $N/deep2.sh sh_base48 48 3
LUCK=$N/luck_share $N/deep2.sh sh_deep48 48 3 $D
LUCK=$N/luck_share $N/deep2.sh sh_base48f 48 3 --fold
LUCK=$N/luck_share $N/deep2.sh sh_deep48f 48 3 $D --fold
for r in 1 2; do
  G2048_NETSHARE=0 LUCK=$N/luck_share $N/deep2.sh pv${r}_base 48 3
  LUCK=$N/luck_share $N/deep2.sh sh${r}_base 48 3
  G2048_NETSHARE=0 LUCK=$N/luck_share $N/deep2.sh pv${r}_basef 48 3 --fold
  LUCK=$N/luck_share $N/deep2.sh sh${r}_basef 48 3 --fold
done

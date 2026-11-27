#!/bin/bash
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/bt
cd /home/amipo/workspace/Glass-of-water/g2048
one() { n=$1; shift; d=$(echo "$*" | tr ' ' '\n' | grep '^D=' | cut -d= -f2); e=$(echo "$*" | tr ' ' '\n' | grep -v '^D=' | tr '\n' ' ');
  runs/qrun.sh math 1 4 -- bash -c "env $e ARM=a SEGS=101,102,103,104,105,106,107,7,6,5,4,3,2,1,0 MASTER=1 /mnt/steamlibrary/g2048math/solver/target/release/depth 3 3 9 2 $d 1 2>/dev/null | grep '^depth\|^plan\|^selfc\|^    ' > $B/cal/e_$n.txt" >/dev/null 2>&1
  echo "$n $(grep '^depth' $B/cal/e_$n.txt | awk '{print $2, $5}' | tr '\n' ' ') $(grep '^selfc' $B/cal/e_$n.txt | cut -c1-120)"; }
mapfile -t L < $B/cal/jobs10.txt
for ((i=0;i<${#L[@]};i+=2)); do one ${L[i]} & [ -n "${L[i+1]}" ] && one ${L[i+1]} & wait; done

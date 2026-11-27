#!/bin/bash
# keeps the two mlfill2 slots queued until the read is made (at most 3 requeues per group); exits on a DIFFERENT byte check
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
cd /home/amipo/workspace/Glass-of-water/g2048; declare -A k=([a]=0 [b]=0)
while [ ! -d $N/mlfill.r.d ]; do
  grep -q DIFFERENT $N/v23xchk.log $N/mlfill2a.log $N/mlfill2b.log 2>/dev/null && { echo "DIFFERENT seen, keeper stops $(date +%H:%M)"; exit 1; }
  for g in a b; do
    if ! ps -eo args | grep -v grep | grep -q "^bash runs/sched/slot.sh speed 9000 $N/mlfill2$g.sh\|^/bin/bash runs/sched/slot.sh speed 9000 $N/mlfill2$g.sh"; then
      case $g in a) s="160 161";; b) s="162 163";; esac; n=0; for x in $s; do for a in base fa fb; do [ -s $N/mlf_${a}_$x.out ] && n=$((n+1)); done; done
      if [ $n -lt 6 ] && [ ${k[$g]} -lt 3 ]; then k[$g]=$((k[$g]+1)); echo "requeue $g ($n of 6 files) at $(date +%H:%M)"
        SLOT_GSHARE=1 setsid nohup bash runs/sched/slot.sh speed 9000 $N/mlfill2$g.sh 56 > /dev/null 2>&1 & fi
    fi; done; sleep 120; done
echo "read made $(date +%H:%M)"

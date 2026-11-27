#!/bin/bash
# every 60 s for 2 h: anon memory of every card client process (pid, age s, Pss_Anon kB, binary, its job)
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sched/mem
end=$(( $(date +%s) + 7200 ))
while [ $(date +%s) -lt $end ]; do
  for p in $(nvidia-smi --query-compute-apps=pid --format=csv,noheader 2>/dev/null); do
    a=$(awk '/^Pss_Anon/{print $2}' /proc/$p/smaps_rollup 2>/dev/null) || continue; [ -n "$a" ] || continue
    [ "$a" -gt 1000000 ] || continue
    echo "$(date +%H:%M:%S) $p $(ps -o etimes= -p $p | tr -d ' ') $a $(basename $(readlink /proc/$p/exe 2>/dev/null)) $(tr '\0' '\n' < /proc/$p/environ 2>/dev/null | grep '^G2048_QJOB=' | cut -d= -f2)"
  done >> $D/grow.log; sleep 60; done

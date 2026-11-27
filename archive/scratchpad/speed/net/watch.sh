#!/bin/bash
# watch.sh (architecture agent): waits until one of the watched slot logs ends with "slot exit" and was not reported yet, prints it, marks it.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
L="cutarm_cut cutarm_off lsarm pgchk cvarma cvarmb deepb gapa gapb gprof_alone"
while true; do for f in $L; do [ -e $N/watch_$f.done ] && continue
  if grep -q "slot exit" $N/$f.log 2>/dev/null; then touch $N/watch_$f.done; echo "#### $f"; grep -v "^G2048\|^ stage" $N/$f.log | cut -c1-260 | tail -40; exit 0; fi; done
  [ $(ls $N/watch_*.done 2>/dev/null | wc -l) -ge 10 ] && { echo "all watched logs reported"; exit 0; }; sleep 120; done

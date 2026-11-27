#!/bin/bash
# architecture agent 2026-11-26 20:51: emit new result and failure lines of stack5go and my arms; state kept in mon/ so a re-arm does not repeat lines.
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv
PAT='^stack5go|^stk5chk|^pairtest (stack5|stack4nd1|stack4st12)[^ ]*: [0-9]* of|^pairretry|chunk [0-9]* failed|Traceback|rror|^f12rep3|Killed'
while true; do
  for f in $A/stack5go.log $A/stk5chk/chk.txt $A/stack5_1.txt $A/stack5_2.txt $A/stack5_3.txt $A/stack5_4.txt $A/stack5_5.txt $A/stack4nd1_resume.txt $A/stack4st12_resume.txt $A/f12rep3.txt; do
    [ -f "$f" ] || continue
    k=$A/mon/$(basename $f).n; seen=$(cat $k 2>/dev/null || echo 0); n=$(wc -l < "$f")
    if [ "$n" -gt "$seen" ]; then tail -n +$((seen+1)) "$f" | head -n $((n-seen)) | grep -E "$PAT" | cut -c1-260 | sed "s|^|$(basename $f): |"; echo $n > $k; fi
  done
  if [ ! -f $A/mon/s5gone ] && ! kill -0 $(cat $A/mon/s5pid) 2>/dev/null; then echo "stack5go.sh (pid $(cat $A/mon/s5pid)) has exited $(date +%H:%M)"; touch $A/mon/s5gone; fi
  sleep 20
done

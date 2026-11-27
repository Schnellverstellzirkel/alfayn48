#!/bin/bash
# anontrace.sh: every 5 s, one line per luck_ct5 client of ct6 (time, pid, output tag, Pss_Anon kB, Rss kB) into N/ct6_anontrace.txt.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
until grep -q "slot exit" $N/ct6a.log 2>/dev/null && grep -q "slot exit" $N/ct6b.log 2>/dev/null; do
  for p in $(pgrep -f "^$N/luck_ct5 "); do c=$(tr '\0' ' ' < /proc/$p/cmdline 2>/dev/null); t=$(echo "$c" | grep -o "ct6_[a-z0-9_]*\.out" | head -1)
    awk -v d=$(date +%s) -v p=$p -v t=$t '/^Pss_Anon/{a=$2} /^Rss/{r=$2} END{print d, p, t, a, r}' /proc/$p/smaps_rollup 2>/dev/null; done >> $N/ct6_anontrace.txt
  sleep 5; done

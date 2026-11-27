#!/bin/bash
# gputrace.sh: every 5 s, card memory per luck_ct5 client of ct6 (time, pid, output tag, MiB) into N/ct6_gputrace.txt, until ct6b ends.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
until grep -q "slot exit" $N/ct6b.log 2>/dev/null; do
  nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | while IFS=', ' read p m; do
    c=$(tr '\0' ' ' < /proc/$p/cmdline 2>/dev/null); case "$c" in *luck_ct5*ct6_*) echo "$(date +%s) $p $(echo "$c" | grep -o "ct6_[a-z0-9_]*\.out" | head -1) $m";; esac; done >> $N/ct6_gputrace.txt
  sleep 5; done

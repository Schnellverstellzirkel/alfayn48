#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A="$*"
for b in rails_ref2 abl_spawned abl_mv4 abl_kept abl_score; do perf stat -e instructions:u -x, -o abl.stat ./$b $A > /dev/null 2>&1; echo "$b $(cut -d, -f1 abl.stat | tail -1)"; done
./abl_cnt $A 2>&1 >/dev/null | tail -1

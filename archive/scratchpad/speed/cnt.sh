#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for b in abl_cnt abl_cnt16; do echo "$b ahead 3:"; ./$b 6 9 --v 13 --ahead 3 --w11 0 --margin 1000 2>&1 >/dev/null | tail -1; echo "$b ahead 4 --no4 2:"; ./$b 6 9 --v 13 --ahead 4 --no4 2 --w11 0 --margin 1000 2>&1 >/dev/null | tail -1; done

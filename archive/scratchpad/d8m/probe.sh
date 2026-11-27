#!/bin/bash
# probe.sh BOARDS OUT: macroxue d8 with its tables (the same move rule as our d8 runs) on each board
cd /mnt/steamlibrary/g2048math/macroxue/run; export MX_NOSAVE=1 MX_BOARDS=$1
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/2048b_probe -d8 -R15 1 2>/dev/null | grep -v Loading > $2

#!/bin/bash
# arm.sh POOL TAG MODE(tab|so): macroxue d4 from the pool boards, trace to mxp/TAG.tr
cd /mnt/steamlibrary/g2048math/macroxue/run; export MX_NOSAVE=1 MX_START=$1
[ "$3" = so ] && export MX_SEARCHONLY=1
n=$(( $(stat -c %s $1) / 8 ))
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/2048b_probe -d4 -R15 -i$n -t /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/$2.tr 9101 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/$2.out 2> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/mxp/$2.err

#!/bin/bash
exec perf record -F 1999 -o ${PERFOUT:-/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/prof1.data} -- /mnt/steamlibrary/g2048math/bin/luck_v23 "$@"

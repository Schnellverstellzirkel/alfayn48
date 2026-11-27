#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed && perf annotate -i /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/p30.data --stdio -s $1 2>/dev/null | grep -E "^ +[0-9]+\.[0-9]+" | sort -rn | head -${2:-40} | cut -c1-140

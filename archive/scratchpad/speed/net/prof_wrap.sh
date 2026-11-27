#!/bin/bash
# prof_wrap.sh: PLAYER_BIN wrapper, runs the profiling luck under perf record (flat samples), output at $PROF_OUT
exec perf record -F 1999 -q -o "$PROF_OUT" -- /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/luck_umf_prof "$@"

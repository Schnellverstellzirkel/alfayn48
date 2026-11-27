#!/bin/bash
# runs/safe.sh GB CMD ARGS...: run a new or untested job with at most GB of address space, and as the first
# victim of the kernel's out-of-memory killer, so that a runaway job dies alone and never takes a long run with it.
gb=$1; shift
echo 1000 > /proc/$$/oom_score_adj
ulimit -v $((gb * 1024 * 1024))
exec "$@"

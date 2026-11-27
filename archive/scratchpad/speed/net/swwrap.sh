#!/bin/bash
exec perf stat -x, -o $PSOUT -e task-clock,user_time,system_time,page-faults,major-faults,context-switches,cpu-migrations -- $BINX "$@"

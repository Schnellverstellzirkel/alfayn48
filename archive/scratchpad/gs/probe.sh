#!/bin/bash
# data agent: CUDA IPC probe, 64 MiB shared between two processes
G=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gs; rm -f $G/h $G/stop; T=$G/repr_gpushare
echo "card before: $(nvidia-smi --query-gpu=memory.used --format=csv,noheader)"
$T serve 16 $G/h $G/stop & sp=$!
for i in $(seq 300); do [ -f $G/h ] && break; sleep 0.1; done
$T open $G/h 16; r=$?
touch $G/stop; wait $sp; echo "open exit $r"

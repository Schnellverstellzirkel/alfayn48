#!/bin/bash
# data agent 2026-11-25: the st14 round-9 list (min 30 + 23,959 added exits) from 2,493 real arrivals at beam K 2^22 (the round-6 list gained +0.023 won at K 2^22 over K 2^20).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
env CLOS_ADDARR=$S/st14ex_add_r9.u64 CLOS_OUTDUMP=$S/st14ex_out_k22r9.bin bash $S/st14clos3.sh 30 4194304 $S/st14_entry_roots.bin > $S/st14ex_k22r9.txt 2>&1

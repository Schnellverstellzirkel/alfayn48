#!/bin/bash
# data agent 2026-11-25: the st14 round-6 list (min 30 + 6097 added exits) from 2,493 real arrivals at beam K 2^22, to resolve the 3.8% beam drop of K 2^20.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
env CLOS_ADDARR=$S/st14ex_add_r6.u64 CLOS_OUTDUMP=$S/st14ex_out_k22.bin bash $S/st14clos3.sh 30 4194304 $S/st14_entry_roots.bin > $S/st14ex_k22.txt 2>&1

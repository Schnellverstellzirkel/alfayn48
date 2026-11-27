#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab
cd $L
for a in "search2 1e5" "search2 1e6" "search4 1e5" "search4 1e6" "search8 1e5" "search8 1e6" "d2roll1 1e6" "d2roll1 1e7" "roll1 1e5" "td1 1e4" "td1 1e5" "td0 1e4" "td0 1e5"; do
  set -- $a; /usr/bin/time -f "  cpu %U s, peak %M KB" python3 fit2.py $L $1 $2 7 $L/fw_$1_$2.bin
done

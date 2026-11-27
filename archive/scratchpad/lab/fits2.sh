#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab
cd $L
/usr/bin/time -f "  cpu %U s, peak %M KB" python3 fit2.py $L/it1 roll1 1e6 8 $L/fw_it1roll1_1e6.bin
for a in "search2 1e5" "search2 1e6" "search4 1e5" "search4 1e6" "search8 1e5" "search8 1e6"; do
  set -- $a; /usr/bin/time -f "  cpu %U s, peak %M KB" python3 fit2.py $L $1 $2 7 $L/fw_$1_$2.bin
done

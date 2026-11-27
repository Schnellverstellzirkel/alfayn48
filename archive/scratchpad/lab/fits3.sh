#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab
cd $L
for a in "td0 1e5" "roll1 394805" "roll1 3937588" "d2roll1 1e8"; do
  set -- $a; /usr/bin/time -f "  cpu %U s, peak %M KB" python3 fit2.py $L $1 $2 7 $L/fw_$1_$2.bin
done

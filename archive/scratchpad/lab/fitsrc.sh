#!/bin/bash
L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab; D=$L/src
for n in 1e3 1e4 1e5; do
  for p in opt 4 8; do /usr/bin/time -f "  cpu %U s, peak %M KB" python3 $L/fit3.py $D/fw_${p}_$n.bin $n $D/games_$p.tsv; done
  /usr/bin/time -f "  cpu %U s, peak %M KB" python3 $L/fit3.py $D/fw_mix_$n.bin $n $D/games_4.tsv $D/games_8.tsv
done
